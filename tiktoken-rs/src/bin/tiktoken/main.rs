mod cli;
mod engine;

use std::io::{self, Write};
use std::process::ExitCode;

use clap::Parser;

fn main() -> ExitCode {
    let args = cli::Args::parse();
    let result = args.run(&engine::Tiktoken, io::stdin().lock());
    match result {
        Ok(output) => {
            if let Err(err) = writeln!(io::stdout().lock(), "{output}") {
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
