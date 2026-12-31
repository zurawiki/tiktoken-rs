mod cli;
mod engine;

use std::io::{self, IsTerminal, Write};
use std::process::ExitCode;

use clap::Parser;

fn main() -> ExitCode {
    let mut argv: Vec<_> = std::env::args_os().collect();
    // Only infer count for input or options. Keep root help, version and
    // unknown subcommands on the normal clap path.
    let implicit_count = match argv.get(1) {
        None => !io::stdin().is_terminal(),
        Some(first) => first.to_str().is_some_and(|arg| {
            matches!(
                arg.split('=').next(),
                Some("--model" | "--output" | "--text")
            ) || arg.starts_with("-m")
                || arg.starts_with("-o")
                || arg.starts_with("-t")
                || matches!(arg, "-" | "--")
        }),
    };
    if implicit_count {
        argv.insert(1, "count".into());
    }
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
                    eprintln!("tiktoken: cannot write stdout: {err}");
                    return ExitCode::FAILURE;
                }
            }
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("tiktoken: {err:#}");
            ExitCode::FAILURE
        }
    }
}
