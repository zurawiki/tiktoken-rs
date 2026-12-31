mod cli;
mod engine;

use std::io::{self, IsTerminal, Write};
use std::process::ExitCode;

use clap::Parser;

fn main() -> ExitCode {
    let args = if std::env::args_os().len() == 1 && !io::stdin().is_terminal() {
        cli::Args::parse_from(["tiktoken", "count"])
    } else {
        cli::Args::parse()
    };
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
