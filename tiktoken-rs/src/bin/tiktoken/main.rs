mod cli;
mod engine;
#[cfg(test)]
mod matrix;

use std::io::{self, IsTerminal, Write};
use std::process::ExitCode;

use anyhow::Context;
use clap::Parser;

fn normalize_args(mut argv: Vec<std::ffi::OsString>, interactive: bool) -> Vec<std::ffi::OsString> {
    // Keep root help and version at the top level. Let clap parse all
    // count options, including aliases and attached values, in one place.
    let implicit_count = match argv.get(1) {
        None => !interactive,
        Some(first) => first.to_str().is_some_and(|arg| {
            arg.starts_with('-') && !matches!(arg, "-h" | "--help" | "-V" | "--version")
        }),
    };
    if implicit_count {
        argv.insert(1, "count".into());
    }
    argv
}

fn run() -> anyhow::Result<()> {
    let argv = normalize_args(std::env::args_os().collect(), io::stdin().is_terminal());
    let output = cli::Args::parse_from(argv).run(&engine::Tiktoken, io::stdin().lock())?;
    let mut stdout = io::stdout().lock();
    match stdout
        .write_all(output.as_bytes())
        .and_then(|()| stdout.flush())
    {
        Err(err) if err.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        result => result.context("cannot write stdout"),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            cli::error(&err);
            ExitCode::FAILURE
        }
    }
}
