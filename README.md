# excel-to-x

Convert Excel files (`.xlsx`, `.xls`) to JSON or ordered row maps.

Source: [github.com/Knackline/rust-excel-to-x](https://github.com/Knackline/rust-excel-to-x).

The first row of each sheet is the header. Every following row becomes an object keyed by those headers.

Rust 1.89 or newer is required.

## Install

From crates.io, once `0.1` is published:

```toml
[dependencies]
excel-to-x = "0.1"
```

From this repository:

```toml
excel-to-x = { git = "https://github.com/Knackline/rust-excel-to-x", tag = "v0.1.1" }
```

Library only, without the CLI (and without `clap`):

```toml
excel-to-x = { version = "0.1", default-features = false }
```

The same flag works on the git dependency: `default-features = false`.

## Library usage

```rust
// JSON string.
// One sheet   -> [{"Name":"Ann", ...}, ...]
// Many sheets -> {"Users": [...], "Orders": [...]}
let json = excel_to_x::json("report.xlsx")?;

// Always keyed by sheet name, as ordered rows (sheet and column order preserved).
let sheets = excel_to_x::sheets("report.xlsx")?;
for (name, rows) in &sheets {
    println!("{name}: {} rows", rows.len());
}

// The same data as a serde_json::Value object keyed by sheet name.
let value = excel_to_x::array("report.xlsx")?;
```

Errors are returned as `ExcelToError` (`NotFound`, `NotReadable`, `InvalidType`, `Parse`, `Json`).

## CLI

```bash
cargo install --git https://github.com/Knackline/rust-excel-to-x.git --tag v0.1.1 excel-to-x

excel-to-x report.xlsx                  # same shape as json()
excel-to-x report.xlsx --format array   # always keyed by sheet name
excel-to-x report.xlsx --sheet Orders   # only one sheet, as an array of rows
excel-to-x report.xlsx --pretty
```

`--sheet` always prints an array of rows for that sheet. A missing sheet exits with an error.

## Behaviour

- Merged cells (`.xlsx`): every cell inside a merged range takes the value of the range's top-left cell. Merged cells in `.xls` are left as stored.
- Dates and datetimes are written as `d/m/Y` strings (for example `15/03/2024`). The time of day is dropped.
- Time-only and duration cells use that same date format. A cell formatted as `12:00` becomes a date in December 1899, and a duration becomes a date in 1900.
- A header cell that is missing is named after its column letter (`B`, `D`, ...), so those columns stay distinct.
- Repeated header text, and headers that are present but empty, share one object key. The later column replaces the earlier one, so a sheet with two `Name` columns keeps only the second.
- Empty cells are `null`. Whole numbers below `1e15` are written as integers (`30`, not `30.0`). Larger whole numbers stay JSON floats (`1000000000000000.0`).
- Formulas return the value cached in the file. A formula with no cached result is `null`.
- The header is the first row that has data, which may not be row 1 when the sheet starts with empty rows.
- The file type is detected from its contents (ZIP for xlsx, OLE for xls), not from the extension or MIME type. A ZIP archive that is not a workbook fails while parsing.

## Development

```bash
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## Author

RAJKUMAR SAMRA ([rajkumarsamra@gmail.com](mailto:rajkumarsamra@gmail.com))

## License

MIT
