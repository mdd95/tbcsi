use csv::ReaderBuilder;
use gpui_kit::SharedString;
use std::path::PathBuf;

use crate::sheet::Sheet;

pub(crate) fn read_csv(path: &PathBuf, delimiter: u8) -> Result<Sheet, csv::Error> {
    let mut reader = ReaderBuilder::new()
        .delimiter(delimiter)
        .has_headers(true)
        .flexible(true)
        .from_path(path)?;

    let headers = reader.headers()?.iter().map(SharedString::from).collect();

    let rows = reader
        .records()
        .map(|row| row.map(|record| record.iter().map(SharedString::from).collect()))
        .collect::<Result<Vec<Vec<SharedString>>, _>>()?;

    Ok(Sheet { headers, rows })
}
