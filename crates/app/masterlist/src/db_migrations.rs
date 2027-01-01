use rusqlite::Connection;
use std::{error::Error, fs, path::Path};

const MIGRATIONS: &'static [&'static str] = &[r#"
CREATE TABLE IF NOT EXISTS job_orders (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    job_order TEXT NOT NULL,
    nature_of_work TEXT,
    work_order TEXT,
    location TEXT NOT NULL,
    description TEXT,
    status TEXT NOT NULL DEFAULT 'pending',
    date_awarded TEXT NOT NULL,
    date_completed TEXT,
    date_created TEXT NOT NULL DEFAULT (datetime('now')),
    date_modified TEXT NOT NULL DEFAULT (datetime('now')),

    CHECK (status IN ('pending', 'completed', 'with_issue', 'cancelled'))
) STRICT;

CREATE UNIQUE INDEX IF NOT EXISTS idx_job_orders_job_order_nocase
ON job_orders(job_order COLLATE NOCASE);

CREATE INDEX IF NOT EXISTS idx_job_orders_status ON job_orders(status);
CREATE INDEX IF NOT EXISTS idx_job_orders_work_order ON job_orders(work_order);

CREATE TRIGGER IF NOT EXISTS trg_job_orders_date_modified
AFTER UPDATE ON job_orders
FOR EACH ROW
WHEN NEW.date_modified = OLD.date_modified
BEGIN
    UPDATE job_orders
    SET date_modified = strftime('%Y-%m-%d', 'now')
    WHERE id = OLD.id;
END;
    "#];

pub fn run(
    conn: &mut Connection,
    data_dir: impl AsRef<Path>,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let raw_version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    let version = usize::try_from(raw_version)
        .map_err(|_| format!("Invalid negative schema version: {}", raw_version))?;
    if version > MIGRATIONS.len() {
        return Err(format!(
            "Database schema v{} is newer than supported v{}",
            version,
            MIGRATIONS.len()
        )
        .into());
    }
    if version == MIGRATIONS.len() {
        return Ok(());
    }
    let has_table: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'job_orders')",
        [],
        |r| r.get(0),
    )?;
    if has_table {
        let dir = data_dir.as_ref();
        fs::create_dir_all(dir)?;

        let backup_path = dir.join(format!("backup.v{}.sqlite3", version));
        if !backup_path.exists() {
            conn.execute("VACUUM INTO ?1", [backup_path.to_string_lossy().as_ref()])?;
        }
    }

    let tx = conn.transaction()?;
    for sql in &MIGRATIONS[version..] {
        tx.execute_batch(sql)?;
    }
    tx.pragma_update(None, "user_version", MIGRATIONS.len() as i64)?;
    tx.commit()?;

    Ok(())
}
