use rusqlite::{Connection, named_params};

use crate::models::FileRecord;

pub(crate) fn insert_files(
    records: &[FileRecord],
    connection: &Connection,
) -> rusqlite::Result<()> {
    for record in records {
        let name = record.name.to_string_lossy();
        let path = record.path.to_string_lossy();
        let extension = record.extension.as_ref().map(|ext| ext.to_string_lossy());
        let size = to_sql_integer(record.size)?;
        let created_at = record.created_at.map(to_sql_integer).transpose()?;
        let modified_at = record.modified_at.map(to_sql_integer).transpose()?;
        let accessed_at = record.accessed_at.map(to_sql_integer).transpose()?;

        connection.execute(
            "INSERT INTO files (
                name, path, extension, size, created_at, modified_at, accessed_at
            ) VALUES (
                :name, :path, :extension, :size, :created_at, :modified_at, :accessed_at
            )",
            named_params! {
                ":name": name,
                ":path": path,
                ":extension": extension,
                ":size": size,
                ":created_at": created_at,
                ":modified_at": modified_at,
                ":accessed_at": accessed_at,
            },
        )?;
    }
    Ok(())
}
fn to_sql_integer(value: u64) -> rusqlite::Result<i64> {
    match i64::try_from(value) {
        Ok(number) => Ok(number),
        Err(err) => Err(rusqlite::Error::ToSqlConversionFailure(Box::new(err))),
    }
}
