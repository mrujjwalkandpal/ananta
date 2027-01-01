#[derive(Debug, Default)]
pub(crate) struct ScanStats {
    pub(crate) files: usize,
    pub(crate) directories: usize,
    pub(crate) symlinks: usize,
    pub(crate) errors: usize,
    pub(crate) total_size: u64,
}
