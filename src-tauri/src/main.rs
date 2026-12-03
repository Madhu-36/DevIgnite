// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use devignite::cli::{
    execute_doctor, execute_list, execute_use, parse_cli_args, print_help, CliCommand,
};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let command = parse_cli_args(&args);

    match command {
        CliCommand::Help => {
            print_help();
        }
        CliCommand::Version => {
            println!("DevIgnite v{}", env!("CARGO_PKG_VERSION"));
        }
        CliCommand::List => {
            if let Err(err) = execute_list() {
                eprintln!("Error listing runtimes: {}", err);
                std::process::exit(1);
            }
        }
        CliCommand::Use { tool, version } => {
            if let Err(err) = execute_use(&tool, &version) {
                eprintln!("Error switching runtime: {}", err);
                std::process::exit(1);
            }
        }
        CliCommand::Doctor => {
            if let Err(err) = execute_doctor() {
                eprintln!("Error running diagnostics: {}", err);
                std::process::exit(1);
            }
        }
        CliCommand::RunGui => {
            devignite::run();
        }
    }
}
