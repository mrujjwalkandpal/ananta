use crate::models::FileRecord;

#[derive(Debug, Default)]
pub(crate) struct IndexStat {
    pub(crate) processed: usize,
    pub(crate) changed: usize,
    pub(crate) unchanged: usize,
}

use rusqlite::{named_params, Connection};

pub(crate) fn insert_files(
    records: &[FileRecord],
    connection: &mut Connection,
) -> rusqlite::Result<IndexStat> {
    let transaction = connection.transaction()?;
    let mut statement = transaction.prepare(
        "INSERT INTO files (
            name, path, extension, size, created_at, modified_at, accessed_at
        ) VALUES (
            :name, :path, :extension, :size, :created_at, :modified_at, :accessed_at
        )
        ON CONFLICT(path) DO UPDATE SET
            name        = excluded.name,
            extension   = excluded.extension,
            size        = excluded.size,
            created_at  = excluded.created_at,
            modified_at = excluded.modified_at,
            accessed_at = excluded.accessed_at
        WHERE files.name        IS NOT excluded.name
           OR files.extension   IS NOT excluded.extension
           OR files.size        IS NOT excluded.size
           OR files.created_at  IS NOT excluded.created_at
           OR files.modified_at IS NOT excluded.modified_at
           OR files.accessed_at IS NOT excluded.accessed_at",
    )?;
    let mut index_stat = IndexStat::default();

    for record in records {
        let name = record.name.to_string_lossy();
        let path = record.path.to_string_lossy();
        let extension = record.extension.as_ref().map(|ext| ext.to_string_lossy());
        let size = to_sql_integer(record.size)?;
        let created_at = record.created_at.map(to_sql_integer).transpose()?;
        let modified_at = record.modified_at.map(to_sql_integer).transpose()?;
        let accessed_at = record.accessed_at.map(to_sql_integer).transpose()?;

        let affected = statement.execute(named_params! {
            ":name": name,
            ":path": path,
            ":extension": extension,
            ":size": size,
            ":created_at": created_at,
            ":modified_at": modified_at,
            ":accessed_at": accessed_at,
        })?;

        if affected > 0 {
            index_stat.changed += 1;
        } else {
            index_stat.unchanged += 1;
        }
    }

    drop(statement);
    transaction.commit()?;
    index_stat.processed = index_stat.changed + index_stat.unchanged;
    Ok(index_stat)
}

fn to_sql_integer(value: u64) -> rusqlite::Result<i64> {
    match i64::try_from(value) {
        Ok(number) => Ok(number),
        Err(err) => Err(rusqlite::Error::ToSqlConversionFailure(Box::new(err))),
    }
}
