use clap::{Parser, Subcommand};
use serde::Serialize;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use iso20022_payment_core::{inspect, validate_full};

#[derive(Debug, Parser)]
#[command(
    name = "iso20022-payment-core",
    version,
    about = "CLI opcional para inspeccionar y validar XML ISO 20022"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    Inspect {
        file: PathBuf,
    },
    Validate {
        #[arg(long)]
        json: bool,
        file: PathBuf,
    },
}

fn main() -> ExitCode {
    match run() {
        Ok(exit_code) => exit_code,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<ExitCode, String> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Inspect { file } => inspect_file(file),
        Commands::Validate { json, file } => validate_file(file, json),
    }
}

fn inspect_file(file: PathBuf) -> Result<ExitCode, String> {
    let xml = read_xml(&file)?;
    let parsed = inspect(&xml).map_err(|error| format!("inspect failed: {error}"))?;

    print_json(&parsed)?;

    Ok(ExitCode::SUCCESS)
}

fn validate_file(file: PathBuf, json: bool) -> Result<ExitCode, String> {
    let xml = read_xml(&file)?;
    let report = validate_full(&xml);

    if json {
        print_json(&report)?;
    } else if report.valid {
        println!(
            "VALID family={} message_type={} message_id={}",
            report.family.as_deref().unwrap_or("unknown"),
            report.message_type.as_deref().unwrap_or("unknown"),
            report.message_id.as_deref().unwrap_or("unknown")
        );
    } else {
        println!(
            "INVALID errors={} warnings={}",
            report.error_count(),
            report.warning_count()
        );

        for issue in &report.issues {
            println!(
                "- {:?} {} {}",
                issue.severity,
                issue.code,
                issue.xpath.as_deref().unwrap_or("")
            );
        }
    }

    if report.valid {
        Ok(ExitCode::SUCCESS)
    } else {
        Ok(ExitCode::FAILURE)
    }
}

fn read_xml(file: &PathBuf) -> Result<String, String> {
    fs::read_to_string(file).map_err(|error| format!("could not read {}: {error}", file.display()))
}

fn print_json<T>(value: &T) -> Result<(), String>
where
    T: Serialize,
{
    let json = serde_json::to_string_pretty(value)
        .map_err(|error| format!("could not serialize output as JSON: {error}"))?;

    println!("{json}");

    Ok(())
}
