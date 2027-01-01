use rusqlite::Connection;
use std::{error::Error, path::Path};

use crate::db_migrations;

pub struct Db(Connection);

impl Db {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let mut conn = Connection::open(&path)?;
        db_migrations::run(&mut conn, &path)?;
        Ok(Self(conn))
    }
}
