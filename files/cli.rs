//! Minimal command-line interface for the Softube Marshall Plexi Super Lead 1959 helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Softube Marshall Plexi Super Lead 1959 v4.3.14 - Windows helper\n\
     \n\
     USAGE:\n\
         softube-marshall-plexi-super-lead-1959-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Softube Marshall Plexi Super Lead 1959\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Softube Marshall Plexi Super Lead 1959 and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
