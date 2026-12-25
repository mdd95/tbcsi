use csv::ReaderBuilder;
use gpui_kit::SharedString;
use std::{error::Error, ffi::OsStr, path::PathBuf};

macro_rules! matches_ext {
    ($ext:expr, $($pat:literal)|+) => {
        $($ext.eq_ignore_ascii_case($pat))||+
    };
}

#[derive(Default)]
pub struct Sheet {
    pub headers: Vec<SharedString>,
    pub rows: Vec<Vec<SharedString>>,
}

impl Sheet {
    pub fn read(path: &PathBuf) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let ext = path.extension().and_then(OsStr::to_str);

        let sheet = match ext {
            Some(e) if matches_ext!(e, "csv") => Self::read_csv(path, b',')?,
            Some(e) if matches_ext!(e, "tsv") => Self::read_csv(path, b'\t')?,
            Some(e) if matches_ext!(e, "xlsx" | "xlsm" | "xls") => todo!(),
            Some(e) => return Err(format!("Unsupported file extension: {}", e).into()),
            _ => return Err("Unsupported file".into()),
        };

        Ok(sheet)
    }

    fn read_csv(path: &PathBuf, delimeter: u8) -> Result<Self, csv::Error> {
        let mut reader = ReaderBuilder::new()
            .delimiter(delimeter)
            .has_headers(true)
            .flexible(true)
            .from_path(path)?;

        let headers = reader.headers()?.iter().map(SharedString::from).collect();

        let rows = reader
            .records()
            .map(|row| row.map(|record| record.iter().map(SharedString::from).collect()))
            .collect::<Result<Vec<Vec<SharedString>>, _>>()?;

        Ok(Self { headers, rows })
    }
}
