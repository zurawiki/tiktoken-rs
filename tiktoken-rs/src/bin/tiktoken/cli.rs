use std::{
    fmt::Write,
    fs,
    io::Read,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use clap::{
    Parser, Subcommand, ValueEnum,
    builder::styling::{AnsiColor, Style},
};
use serde::Serialize;

use crate::engine::{Codec, Engine};

const DEFAULT_MODEL: &str = "gpt-6.3-astra";

#[derive(Parser)]
#[command(
    name = "tiktoken",
    version,
    about = "Count, encode and decode tokens locally and inspect model context windows",
    after_help = "\
Examples:
  echo 'Hello world' | tiktoken -m gpt2
  printf 'hello world' | tiktoken count
  tiktoken count -m gpt-4o -o json prompt.txt
  tiktoken count --text 'hello world'
  tiktoken encode -m gpt-4o prompt.txt | tiktoken decode -m gpt-4o
  tiktoken get encodings
  tiktoken get models -o wide"
)]
pub enum Args {
    /// Count ordinary tokens in one UTF-8 input, preserving whitespace
    Count(Input),
    /// Encode ordinary UTF-8 text as space-separated token IDs or a JSON array
    Encode(Input),
    /// Decode whitespace-separated IDs or a JSON array to UTF-8 without adding a newline
    Decode(Input),
    /// Inspect the local model catalog
    #[command(subcommand)]
    Get(Resource),
}

#[derive(clap::Args)]
pub struct Input {
    #[arg(short, long, help = format!("Model name or snapshot (default: {DEFAULT_MODEL}, warns on stderr)"))]
    model: Option<String>,
    /// Select an encoding directly instead of a model (see `get encodings`)
    #[arg(short, long, visible_alias = "tokenizer", conflicts_with = "model")]
    encoding: Option<String>,
    /// Output format
    #[arg(short, long, value_enum, default_value = "plain")]
    output: OutputFormat,
    /// Read literal text or token IDs instead of reading a file or stdin
    #[arg(short, long, conflicts_with = "file")]
    text: Option<String>,
    /// File to read (default or - for stdin)
    file: Option<PathBuf>,
}

#[derive(Subcommand)]
pub enum Resource {
    /// List available tokenizer encodings
    Encodings {
        #[arg(short, long, value_enum, default_value = "name")]
        output: EncodingOutput,
    },
    /// List registered names and aliases, excluding prefix-only matches
    Models {
        /// Output format
        #[arg(short, long, value_enum, default_value = "name")]
        output: ModelOutput,
    },
}

#[derive(Clone, ValueEnum)]
pub enum EncodingOutput {
    Name,
    Json,
}

#[derive(Clone, ValueEnum)]
pub enum OutputFormat {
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
    model: Option<&'a str>,
    encoding: &'a str,
    token_count: usize,
    context_size: Option<usize>,
    remaining_tokens: Option<usize>,
    usage_percentage: Option<f64>,
}

#[derive(Serialize)]
struct Model {
    name: &'static str,
    encoding: &'static str,
    context_size: Option<usize>,
}

// Format the entire diagnostic before writing so pipeline stages sharing
// stderr cannot interleave the individual style and message fragments.
fn diagnostic(render: impl FnOnce(&dyn Fn(AnsiColor) -> Style) -> String) {
    use std::io::Write;
    let mut stderr = anstream::stderr();
    let color = stderr.current_choice() != anstream::ColorChoice::Never;
    let line = render(&|c| {
        if color {
            c.on_default().bold()
        } else {
            Style::new()
        }
    });
    let _ = stderr.write_all(line.as_bytes());
}

fn warn(command: &str, message: std::fmt::Arguments<'_>) {
    diagnostic(|style| {
        let yellow = style(AnsiColor::Yellow);
        format!("tiktoken {command}: {yellow}warning:{yellow:#} {message}\n")
    });
}

pub fn error(err: &anyhow::Error) {
    diagnostic(|style| {
        let red = style(AnsiColor::Red);
        let cyan = style(AnsiColor::Cyan);
        if err.is::<std::num::ParseIntError>() {
            format!(
                "{red}error:{red:#} {err}\n  {cyan}help:{cyan:#} pass unsigned token IDs to `tiktoken decode`, or use `tiktoken encode` for text\n"
            )
        } else if err.is::<serde_json::Error>() {
            format!(
                "{red}error:{red:#} {err:#}\n  {cyan}help:{cyan:#} use a JSON array like [15, 16] or whitespace-separated IDs like 15 16\n"
            )
        } else {
            format!("{red}error:{red:#} {err:#}\n")
        }
    });
}

fn parse_ids(input: &str) -> Result<Vec<u32>> {
    if input.trim_start().starts_with('[') {
        return serde_json::from_str(input).context("expected a JSON array of unsigned token IDs");
    }
    input
        .split_whitespace()
        .enumerate()
        .map(|(index, id)| {
            id.parse::<u32>()
                .with_context(|| format!("invalid token ID at position {}", index + 1))
        })
        .collect()
}

struct Resolved<'a, C> {
    model: Option<&'a str>,
    encoding: &'a str,
    codec: C,
    input: String,
}

impl Input {
    fn resolve(
        &self,
        command: &str,
        engine: &impl Engine,
        stdin: impl Read,
    ) -> Result<Resolved<'_, impl Codec>> {
        let (model, encoding) = if let Some(name) = self.encoding.as_deref() {
            (None, name)
        } else {
            let model = self.model.as_deref().unwrap_or(DEFAULT_MODEL);
            let encoding = engine.encoding_for_model(model)?;
            if self.model.is_none() {
                warn(
                    command,
                    format_args!("assuming model {model} and encoding {encoding}"),
                );
            } else if let Some(source) = engine.estimated_from(model) {
                warn(
                    command,
                    format_args!("estimating encoding {encoding} and context window from {source}"),
                );
            }
            (Some(model), encoding)
        };
        // Resolve before blocking on a possibly unbounded pipe.
        let codec = engine.codec(encoding)?;
        let input = read_input(self.text.as_deref(), self.file.as_deref(), stdin)?;
        Ok(Resolved {
            model,
            encoding,
            codec,
            input,
        })
    }
}

impl Args {
    pub fn run(self, engine: &impl Engine, stdin: impl Read) -> Result<String> {
        let raw = matches!(
            &self,
            Self::Decode(Input {
                output: OutputFormat::Plain,
                ..
            })
        );
        let mut output = self.render(engine, stdin)?;
        if !raw {
            output.push('\n');
        }
        Ok(output)
    }

    fn render(self, engine: &impl Engine, stdin: impl Read) -> Result<String> {
        match self {
            Self::Encode(args) => {
                let Resolved { codec, input, .. } = args.resolve("encode", engine, stdin)?;
                let ids = codec.encode(&input);
                match args.output {
                    OutputFormat::Json => Ok(serde_json::to_string(&ids)?),
                    OutputFormat::Plain => {
                        let mut line = String::new();
                        for id in ids {
                            if !line.is_empty() {
                                line.push(' ');
                            }
                            write!(line, "{id}")?;
                        }
                        Ok(line)
                    }
                }
            }
            Self::Decode(args) => {
                let Resolved { codec, input, .. } = args.resolve("decode", engine, stdin)?;
                let text = codec.decode(&parse_ids(&input)?)?;
                match args.output {
                    OutputFormat::Plain => Ok(text),
                    OutputFormat::Json => Ok(serde_json::to_string(&text)?),
                }
            }
            Self::Count(args) => {
                let Resolved {
                    model,
                    encoding,
                    codec,
                    input,
                } = args.resolve("count", engine, stdin)?;
                let token_count = codec.count(&input);
                if matches!(args.output, OutputFormat::Plain) {
                    return Ok(token_count.to_string());
                }
                let context_size = model.and_then(|name| engine.context_size(name));
                Ok(serde_json::to_string(&Count {
                    model,
                    encoding,
                    token_count,
                    context_size,
                    remaining_tokens: context_size.map(|n| n.saturating_sub(token_count)),
                    usage_percentage: context_size
                        .filter(|&n| n > 0)
                        .map(|n| token_count as f64 * 100.0 / n as f64),
                })?)
            }
            Self::Get(Resource::Encodings { output }) => {
                let names: Vec<_> = engine.encodings().collect();
                match output {
                    EncodingOutput::Name => Ok(names.join("\n")),
                    EncodingOutput::Json => Ok(serde_json::to_string(&names)?),
                }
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
                            .map(|name| {
                                Ok(Model {
                                    name,
                                    encoding: engine.encoding_for_model(name)?,
                                    context_size: engine.context_size(name),
                                })
                            })
                            .collect::<Result<_>>()?;
                        Ok(serde_json::to_string(&rows)?)
                    }
                }
            }
        }
    }
}

fn read_input(text: Option<&str>, file: Option<&Path>, mut stdin: impl Read) -> Result<String> {
    if let Some(text) = text {
        return Ok(text.to_owned());
    }
    if let Some(path) = file.filter(|p| *p != Path::new("-")) {
        return fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()));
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

    impl Codec for Fake {
        fn count(&self, text: &str) -> usize {
            text.len()
        }
        fn encode(&self, text: &str) -> Vec<u32> {
            text.bytes().map(u32::from).collect()
        }
        fn decode(&self, ids: &[u32]) -> Result<String> {
            let bytes = ids
                .iter()
                .copied()
                .map(u8::try_from)
                .collect::<Result<Vec<_>, _>>()?;
            Ok(String::from_utf8(bytes)?)
        }
    }

    impl Engine for Fake {
        fn encoding_for_model(&self, _: &str) -> Result<&'static str> {
            Ok("fake")
        }
        fn encodings(&self) -> impl Iterator<Item = &'static str> {
            ["fake"].into_iter()
        }
        fn codec(&self, _: &str) -> Result<impl Codec> {
            Ok(Fake)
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
    fn commands_use_the_injected_codec() {
        let encode = Args::parse_from(["tiktoken", "encode", "-m", "fake"]);
        let ids = encode.run(&Fake, "é".as_bytes()).unwrap();
        assert_eq!(ids, "195 169\n");
        let decode = Args::parse_from(["tiktoken", "decode", "-m", "fake"]);
        assert_eq!(decode.run(&Fake, ids.as_bytes()).unwrap(), "é");
    }

    #[test]
    fn catalog_order_is_independent_of_engine_order() {
        let args = Args::parse_from(["tiktoken", "get", "models"]);
        assert_eq!(args.run(&Fake, std::io::empty()).unwrap(), "a\nz\n");
    }
}
