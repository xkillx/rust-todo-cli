mod cli;
mod model;
mod service;
mod storage;

use clap::{CommandFactory, Parser};
use clap_complete::{generate, Shell};
use colored::Colorize;
use std::io::stdout;
use std::process::ExitCode;

fn main() -> ExitCode {
    // Check for --completion flag first (before normal parsing)
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 && args[1] == "--completion" {
        if args.len() < 3 {
            eprintln!("Usage: todo --completion <shell>");
            eprintln!("Supported shells: bash, zsh, fish, powershell, elvish");
            return ExitCode::FAILURE;
        }

        let shell = match args[2].as_str() {
            "bash" => Shell::Bash,
            "zsh" => Shell::Zsh,
            "fish" => Shell::Fish,
            "powershell" => Shell::PowerShell,
            "elvish" => Shell::Elvish,
            _ => {
                eprintln!("Unsupported shell: {}", args[2]);
                eprintln!("Supported shells: bash, zsh, fish, powershell, elvish");
                return ExitCode::FAILURE;
            }
        };

        let mut cmd = cli::Cli::command();
        generate(shell, &mut cmd, "todo", &mut stdout());
        return ExitCode::SUCCESS;
    }

    // Parse CLI arguments normally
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
