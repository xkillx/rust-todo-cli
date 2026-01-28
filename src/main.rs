mod cli;
mod model;
mod service;
mod storage;

use clap::Parser;
use colored::Colorize;
use std::process::ExitCode;

fn main() -> ExitCode {
    // Parse CLI arguments
    let cli = match cli::Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) => {
            // Clap prints the error message automatically
            e.print().unwrap();
            return ExitCode::FAILURE;
        }
    };

    // Run the CLI
    if let Err(e) = cli.run() {
        eprintln!("{} {}", "Error:".red().bold(), e);
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}
