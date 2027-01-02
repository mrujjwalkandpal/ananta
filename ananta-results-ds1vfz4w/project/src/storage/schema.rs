use rusqlite::Connection;

pub(crate) fn initialize_schema(connection: &Connection) -> rusqlite::Result<()> {
    connection.execute(
        "CREATE TABLE IF NOT EXISTS files (
            id INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            path TEXT NOT NULL UNIQUE,
            extension TEXT,
            size INTEGER NOT NULL CHECK(size >= 0),
            created_at INTEGER,
            modified_at INTEGER,
            accessed_at INTEGER
        )",
        [],
    )?;
    Ok(())
}
