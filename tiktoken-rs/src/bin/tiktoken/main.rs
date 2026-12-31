mod cli;
mod engine;
#[cfg(test)]
mod matrix;

use std::io::{self, IsTerminal, Write};
use std::process::ExitCode;

use clap::Parser;

fn normalize_args(mut argv: Vec<std::ffi::OsString>, interactive: bool) -> Vec<std::ffi::OsString> {
    // Only infer count for input or options. Keep root help, version and
    // unknown subcommands on the normal clap path.
    let implicit_count = match argv.get(1) {
        None => !interactive,
        Some(first) => first.to_str().is_some_and(|arg| {
            matches!(
                arg.split('=').next(),
                Some("--model" | "--encoding" | "--tokenizer" | "--output" | "--text")
            ) || arg.starts_with("-m")
                || arg.starts_with("-e")
                || arg.starts_with("-o")
                || arg.starts_with("-t")
                || matches!(arg, "-" | "--")
        }),
    };
    if implicit_count {
        argv.insert(1, "count".into());
    }
    argv
}

fn main() -> ExitCode {
    let argv = normalize_args(std::env::args_os().collect(), io::stdin().is_terminal());
    let args = cli::Args::parse_from(argv);
    let result = args.run(&engine::Tiktoken, io::stdin().lock());
    match result {
        Ok(output) => {
            let mut stdout = io::stdout().lock();
            if let Err(err) = stdout
                .write_all(output.as_bytes())
                .and_then(|()| stdout.flush())
            {
                if err.kind() != io::ErrorKind::BrokenPipe {
                    cli::error(&anyhow::Error::new(err).context("cannot write stdout"));
                    return ExitCode::FAILURE;
                }
            }
            ExitCode::SUCCESS
        }
        Err(err) => {
            cli::error(&err);
            ExitCode::FAILURE
        }
    }
}
