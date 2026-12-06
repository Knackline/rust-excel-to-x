use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, ValueEnum};
use serde_json::Value;

#[derive(Clone, ValueEnum)]
enum Format {
    /// Single sheet: array of rows. Multiple sheets: object keyed by sheet name.
    Json,
    /// Always an object keyed by sheet name.
    Array,
}

/// Convert an Excel file to JSON.
#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// Path to an .xlsx or .xls file
    file: PathBuf,

    /// Output shape
    #[arg(long, value_enum, default_value = "json")]
    format: Format,

    /// Only output the given sheet (array of rows)
    #[arg(long)]
    sheet: Option<String>,

    /// Pretty-print the JSON
    #[arg(long)]
    pretty: bool,
}

fn run(cli: Cli) -> Result<String, Box<dyn std::error::Error>> {
    let value = if let Some(name) = &cli.sheet {
        let mut all = excel_to_x::array(&cli.file)?;
        all.get_mut(name)
            .map(Value::take)
            .ok_or_else(|| format!("Sheet not found: {name}"))?
    } else {
        match cli.format {
            Format::Json => excel_to_x::json_value(&cli.file)?,
            Format::Array => excel_to_x::array(&cli.file)?,
        }
    };

    Ok(if cli.pretty {
        serde_json::to_string_pretty(&value)?
    } else {
        serde_json::to_string(&value)?
    })
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
