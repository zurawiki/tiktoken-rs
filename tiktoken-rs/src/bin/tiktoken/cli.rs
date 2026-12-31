use std::{
    fmt::Write,
    fs,
    io::Read,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use clap::{Parser, Subcommand, ValueEnum, builder::styling::AnsiColor};
use serde::Serialize;

use crate::engine::Engine;

const DEFAULT_MODEL: &str = "gpt-6.3-astra";

#[derive(Parser)]
#[command(
    name = "tiktoken",
    version,
    about = "Count tokens locally and inspect model context windows",
    after_help = "\
Examples:
  echo 'Hello world' | tiktoken -m gpt2
  printf 'hello world' | tiktoken count
  tiktoken count -m gpt-4o -o json prompt.txt
  tiktoken count --text 'hello world'
  tiktoken get models -o wide"
)]
pub enum Args {
    /// Count ordinary tokens in one UTF-8 input, preserving whitespace
    Count {
        #[arg(short, long, help = format!("Model name or snapshot (default: {DEFAULT_MODEL}, warns on stderr)"))]
        model: Option<String>,
        /// Output format
        #[arg(short, long, value_enum, default_value = "plain")]
        output: CountOutput,
        /// Count literal text instead of reading a file or stdin
        #[arg(short, long, conflicts_with = "file")]
        text: Option<String>,
        /// File to read (default or - for stdin)
        file: Option<PathBuf>,
    },
    /// Inspect the local model catalog
    #[command(subcommand)]
    Get(Resource),
}

#[derive(Subcommand)]
pub enum Resource {
    /// List registered names and aliases, excluding prefix-only matches
    Models {
        /// Output format
        #[arg(short, long, value_enum, default_value = "name")]
        output: ModelOutput,
    },
}

#[derive(Clone, ValueEnum)]
pub enum CountOutput {
    Plain,
    Json,
}

#[derive(Clone, ValueEnum)]
pub enum ModelOutput {
    Name,
    Wide,
    Json,
}

#[derive(Serialize)]
struct Count<'a> {
    model: &'a str,
    token_count: usize,
    context_size: Option<usize>,
    remaining_tokens: Option<usize>,
    usage_percentage: Option<f64>,
}

#[derive(Serialize)]
struct Model {
    name: &'static str,
    context_size: Option<usize>,
}

fn warn(message: std::fmt::Arguments<'_>) {
    let yellow = AnsiColor::Yellow.on_default().bold();
    anstream::eprintln!("tiktoken: {yellow}warning:{yellow:#} {message}");
}

impl Args {
    pub fn run(self, engine: &impl Engine, stdin: impl Read) -> Result<String> {
        match self {
            Self::Count {
                model,
                output,
                text,
                file,
            } => {
                let model = model.as_deref().unwrap_or_else(|| {
                    warn(format_args!("no model specified, assuming {DEFAULT_MODEL}"));
                    DEFAULT_MODEL
                });
                // Resolve the model before blocking on a possibly unbounded pipe.
                let count = engine.counter(model)?;
                if let Some(source) = engine.estimated_from(model) {
                    warn(format_args!(
                        "estimating tokenizer and context window from {source}"
                    ));
                }
                let input = read_input(text, file, stdin)?;
                let token_count = count(&input);
                if matches!(output, CountOutput::Plain) {
                    return Ok(token_count.to_string());
                }
                let context_size = engine.context_size(model);
                Ok(serde_json::to_string(&Count {
                    model,
                    token_count,
                    context_size,
                    remaining_tokens: context_size.map(|n| n.saturating_sub(token_count)),
                    usage_percentage: context_size
                        .filter(|&n| n > 0)
                        .map(|n| token_count as f64 * 100.0 / n as f64),
                })?)
            }
            Self::Get(Resource::Models { output }) => {
                let mut names: Vec<_> = engine.models().collect();
                names.sort_unstable();
                match output {
                    ModelOutput::Name => Ok(names.join("\n")),
                    ModelOutput::Wide => {
                        let mut table = String::from("MODEL\tCONTEXT");
                        for name in names {
                            let size = engine
                                .context_size(name)
                                .map_or_else(|| "-".into(), |n| n.to_string());
                            write!(table, "\n{name}\t{size}")?;
                        }
                        Ok(table)
                    }
                    ModelOutput::Json => {
                        let rows: Vec<_> = names
                            .into_iter()
                            .map(|name| Model {
                                name,
                                context_size: engine.context_size(name),
                            })
                            .collect();
                        Ok(serde_json::to_string(&rows)?)
                    }
                }
            }
        }
    }
}

fn read_input(text: Option<String>, file: Option<PathBuf>, mut stdin: impl Read) -> Result<String> {
    if let Some(text) = text {
        return Ok(text);
    }
    if let Some(path) = file.filter(|p| p != Path::new("-")) {
        return fs::read_to_string(&path)
            .with_context(|| format!("cannot read {}", path.display()));
    }
    let mut buf = String::new();
    stdin
        .read_to_string(&mut buf)
        .context("cannot read stdin")?;
    Ok(buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fake;

    impl Engine for Fake {
        fn counter(&self, _: &str) -> Result<impl Fn(&str) -> usize> {
            Ok(str::len)
        }

        fn context_size(&self, _: &str) -> Option<usize> {
            Some(2)
        }

        fn estimated_from(&self, _: &str) -> Option<&'static str> {
            None
        }

        fn models(&self) -> impl Iterator<Item = &'static str> {
            ["z", "a"].into_iter()
        }
    }

    #[test]
    fn over_budget_input_preserves_usage_and_clamps_remaining_capacity() {
        let args = Args::parse_from(["tiktoken", "count", "--model", "fake", "-o", "json"]);
        let output = args.run(&Fake, "abc".as_bytes()).unwrap();
        let result: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(result["token_count"], 3);
        assert_eq!(result["remaining_tokens"], 0);
        assert_eq!(result["usage_percentage"], 150.0);
    }

    #[test]
    fn catalog_order_is_independent_of_engine_order() {
        let args = Args::parse_from(["tiktoken", "get", "models"]);
        assert_eq!(args.run(&Fake, std::io::empty()).unwrap(), "a\nz");
    }
}
