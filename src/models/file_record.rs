use std::ffi::OsString;
use std::path::PathBuf;

#[derive(Debug)]
pub(crate) struct FileRecord {
    pub(crate) name: OsString,
    pub(crate) path: PathBuf,
    pub(crate) extension: Option<OsString>,
    pub(crate) size: u64,
    pub(crate) created_at: Option<u64>,
    pub(crate) modified_at: Option<u64>,
    pub(crate) accessed_at: Option<u64>,
}
