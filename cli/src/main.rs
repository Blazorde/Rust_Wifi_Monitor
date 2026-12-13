mod cli;
mod commands;
mod link;
mod port;

use std::process::ExitCode;

use clap::Parser;

use crate::cli::{Cli, Command, DeviceCommand};

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match &cli.command {
        Command::Device(DeviceCommand::Info) => {
            commands::device_info(&cli.connection, cli.verbose)
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Erreur : {error:#}");
            ExitCode::FAILURE
        }
    }
}
