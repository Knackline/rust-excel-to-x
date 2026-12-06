//! Convert Excel (`.xlsx` / `.xls`) files to JSON or ordered row maps.
//!
//! Rust port of the Laravel package `knackline/excel-to-x`.
//! The first row of every sheet is the header; each following row becomes an
//! object keyed by those headers.

mod error;
mod reader;

use std::path::Path;

use indexmap::IndexMap;
use serde_json::{Map, Value};

pub use error::{ExcelToError, Result};
pub use reader::Row;

/// All sheets as rows, always keyed by sheet name (PHP `ExcelTo::collection`).
pub fn sheets(path: impl AsRef<Path>) -> Result<IndexMap<String, Vec<Row>>> {
    reader::load_sheets(path.as_ref())
}

/// All sheets as a JSON object keyed by sheet name (PHP `ExcelTo::array`).
pub fn array(path: impl AsRef<Path>) -> Result<Value> {
    Ok(sheets_to_object(sheets(path)?))
}

/// JSON string (PHP `ExcelTo::json`).
///
/// A single-sheet workbook yields a plain array of row objects; a workbook with
/// several sheets yields an object keyed by sheet name.
pub fn json(path: impl AsRef<Path>) -> Result<String> {
    Ok(serde_json::to_string(&json_value(path)?)?)
}

/// Same data as [`json`], as a [`Value`] (used by the CLI for pretty printing).
pub fn json_value(path: impl AsRef<Path>) -> Result<Value> {
    let mut all = sheets(path)?;
    if all.len() == 1 {
        let (_, rows) = all.swap_remove_index(0).expect("one sheet");
        Ok(rows_to_value(rows))
    } else if all.is_empty() {
        Ok(Value::Array(Vec::new()))
    } else {
        Ok(sheets_to_object(all))
    }
}

fn rows_to_value(rows: Vec<Row>) -> Value {
    Value::Array(rows.into_iter().map(Value::Object).collect())
}

fn sheets_to_object(sheets: IndexMap<String, Vec<Row>>) -> Value {
    let map: Map<String, Value> = sheets
        .into_iter()
        .map(|(name, rows)| (name, rows_to_value(rows)))
        .collect();
    Value::Object(map)
}
