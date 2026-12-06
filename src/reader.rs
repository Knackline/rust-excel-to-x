use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

use calamine::{open_workbook, Data, Dimensions, Range, Reader, Xls, Xlsx};
use indexmap::IndexMap;
use serde_json::{Map, Number, Value};

use crate::error::{ExcelToError, Result};

/// One data row: header (first row) -> cell value, in column order.
pub type Row = Map<String, Value>;

const ZIP_MAGIC: [u8; 4] = [0x50, 0x4B, 0x03, 0x04];
const OLE_MAGIC: [u8; 4] = [0xD0, 0xCF, 0x11, 0xE0];

enum Format {
    Xlsx,
    Xls,
}

/// Load every sheet of the workbook as rows keyed by the header row.
pub fn load_sheets(path: &Path) -> Result<IndexMap<String, Vec<Row>>> {
    match detect_format(path)? {
        Format::Xlsx => {
            let mut workbook = open_workbook::<Xlsx<BufReader<File>>, _>(path)
                .map_err(|e| ExcelToError::Parse(e.to_string()))?;
            let mut sheets = IndexMap::new();
            for name in workbook.sheet_names() {
                let range = workbook
                    .worksheet_range(&name)
                    .map_err(|e| ExcelToError::Parse(e.to_string()))?;
                let merges = workbook
                    .merge_cells_by_sheet_name(&name)
                    .map_err(|e| ExcelToError::Parse(e.to_string()))?;
                sheets.insert(name, rows_from_range(&range, &merges));
            }
            Ok(sheets)
        }
        Format::Xls => {
            let mut workbook = open_workbook::<Xls<BufReader<File>>, _>(path)
                .map_err(|e| ExcelToError::Parse(e.to_string()))?;

            let mut sheets = IndexMap::new();
            for name in workbook.sheet_names() {
                let range = workbook
                    .worksheet_range(&name)
                    .map_err(|e| ExcelToError::Parse(e.to_string()))?;
                sheets.insert(name, rows_from_range(&range, &[]));
            }
            Ok(sheets)
        }
    }
}

fn detect_format(path: &Path) -> Result<Format> {
    if !path.exists() {
        return Err(ExcelToError::NotFound(path.to_path_buf()));
    }

    let mut file = File::open(path).map_err(|_| ExcelToError::NotReadable(path.to_path_buf()))?;
    let mut magic = [0u8; 4];
    // Files shorter than the magic number cannot be a spreadsheet.
    file.read_exact(&mut magic)
        .map_err(|_| ExcelToError::InvalidType(path.to_path_buf()))?;

    if magic == ZIP_MAGIC {
        Ok(Format::Xlsx)
    } else if magic == OLE_MAGIC {
        Ok(Format::Xls)
    } else {
        Err(ExcelToError::InvalidType(path.to_path_buf()))
    }
}

/// First row of the range is the header; remaining rows become objects.
fn rows_from_range(range: &Range<Data>, merges: &[Dimensions]) -> Vec<Row> {
    let Some((start_row, start_col)) = range.start() else {
        return Vec::new();
    };

    let mut rows = range.rows();
    let Some(header_row) = rows.next() else {
        return Vec::new();
    };
    let headers: Vec<String> = header_row
        .iter()
        .enumerate()
        .map(|(index, cell)| header_name(cell, start_col + index as u32))
        .collect();

    rows.enumerate()
        .map(|(offset, row)| {
            let abs_row = start_row + 1 + offset as u32;
            let mut out = Row::new();
            for (index, header) in headers.iter().enumerate() {
                let abs_col = start_col + index as u32;
                let cell = merged_origin(merges, abs_row, abs_col)
                    .and_then(|pos| range.get_value(pos))
                    .or_else(|| row.get(index))
                    .unwrap_or(&Data::Empty);
                out.insert(header.clone(), cell_to_json(cell));
            }
            out
        })
        .collect()
}

/// Top-left cell of the merged range containing (row, col), if any.
fn merged_origin(merges: &[Dimensions], row: u32, col: u32) -> Option<(u32, u32)> {
    merges
        .iter()
        .find(|d| row >= d.start.0 && row <= d.end.0 && col >= d.start.1 && col <= d.end.1)
        .map(|d| d.start)
}

/// Blank headers are named after their column letter so they don't overwrite each other.
fn header_name(cell: &Data, col: u32) -> String {
    match cell {
        Data::Empty => column_letter(col),
        other => other.to_string(),
    }
}

fn column_letter(col: u32) -> String {
    let mut letters = Vec::new();
    let mut n = col + 1;
    while n > 0 {
        n -= 1;
        letters.push(b'A' + (n % 26) as u8);
        n /= 26;
    }
    letters.reverse();
    String::from_utf8(letters).expect("ASCII letters")
}

fn cell_to_json(cell: &Data) -> Value {
    match cell {
        Data::Empty => Value::Null,
        Data::Int(i) => Value::from(*i),
        Data::Float(f) => float_to_json(*f),
        Data::Bool(b) => Value::Bool(*b),
        Data::String(s) | Data::DateTimeIso(s) | Data::DurationIso(s) => Value::String(s.clone()),
        Data::DateTime(dt) => match dt.as_datetime() {
            Some(date) => Value::String(date.format("%d/%m/%Y").to_string()),
            None => float_to_json(dt.as_f64()),
        },
        Data::Error(e) => Value::String(e.to_string()),
    }
}

/// Whole numbers become JSON integers (30, not 30.0), as PHP's `json_encode` does.
fn float_to_json(f: f64) -> Value {
    if f.fract() == 0.0 && f.abs() < 1e15 {
        Value::from(f as i64)
    } else {
        Number::from_f64(f).map_or(Value::Null, Value::Number)
    }
}
