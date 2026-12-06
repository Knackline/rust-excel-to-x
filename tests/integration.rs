use std::path::PathBuf;

use excel_to_x::ExcelToError;
use serde_json::{json, Value};

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

#[test]
fn it_can_convert_excel_to_json() {
    // Port of PHP ExcelToTest::it_can_convert_excel_to_json
    let output = excel_to_x::json(fixture("single.xlsx")).unwrap();
    assert!(serde_json::from_str::<Value>(&output).is_ok());
}

#[test]
fn single_sheet_json_is_a_plain_array_of_rows() {
    let value: Value =
        serde_json::from_str(&excel_to_x::json(fixture("single.xlsx")).unwrap()).unwrap();

    assert!(value.is_array());
    assert_eq!(value.as_array().unwrap().len(), 3);
    assert_eq!(value[0]["Name"], "Ann");
    assert_eq!(value[0]["Age"], 30);
}

#[test]
fn multiple_sheets_json_is_keyed_by_sheet_name() {
    let value: Value =
        serde_json::from_str(&excel_to_x::json(fixture("multi.xlsx")).unwrap()).unwrap();

    assert_eq!(
        value,
        json!({
            "Users": [
                {"id": 1, "email": "a@x.io"},
                {"id": 2, "email": "b@x.io"}
            ],
            "Orders": [{"sku": "A-1", "qty": 2.5}]
        })
    );
}

#[test]
fn array_is_always_keyed_by_sheet_name() {
    let value = excel_to_x::array(fixture("single.xlsx")).unwrap();

    assert!(value.is_object());
    assert_eq!(value["People"].as_array().unwrap().len(), 3);
}

#[test]
fn sheets_keep_sheet_and_column_order() {
    let sheets = excel_to_x::sheets(fixture("multi.xlsx")).unwrap();

    assert_eq!(sheets.keys().collect::<Vec<_>>(), ["Users", "Orders"]);
    let columns: Vec<_> = sheets["Users"][0].keys().collect();
    assert_eq!(columns, ["id", "email"]);
}

#[test]
fn merged_cells_take_the_top_left_value() {
    let sheets = excel_to_x::sheets(fixture("single.xlsx")).unwrap();
    let people = &sheets["People"];

    // Team B2:B3 is merged, so Bob inherits Ann's team; Cy's team stays empty.
    assert_eq!(people[0]["Team"], "Core");
    assert_eq!(people[1]["Team"], "Core");
    assert_eq!(people[2]["Team"], Value::Null);
}

#[test]
fn dates_are_formatted_day_month_year() {
    let sheets = excel_to_x::sheets(fixture("single.xlsx")).unwrap();
    let people = &sheets["People"];

    assert_eq!(people[0]["Joined"], "15/03/2024");
    assert_eq!(people[1]["Joined"], "01/12/2023");
    assert_eq!(people[2]["Joined"], Value::Null);
}

#[test]
fn missing_file_is_reported() {
    let error = excel_to_x::json(fixture("does-not-exist.xlsx")).unwrap_err();

    assert!(matches!(error, ExcelToError::NotFound(_)));
    assert!(error.to_string().starts_with("File does not exist:"));
}

#[test]
fn wrong_file_type_is_rejected() {
    let error = excel_to_x::json(fixture("not-excel.txt")).unwrap_err();

    assert!(matches!(error, ExcelToError::InvalidType(_)));
}

#[test]
fn blank_headers_are_named_after_their_column_letter() {
    let sheets = excel_to_x::sheets(fixture("blank-header.xlsx")).unwrap();
    let row = &sheets["Sheet"][0];

    assert_eq!(row.keys().collect::<Vec<_>>(), ["id", "B", "name", "D"]);
    assert_eq!(row["B"], "a");
    assert_eq!(row["D"], "b");
}
