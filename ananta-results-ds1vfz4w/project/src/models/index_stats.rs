#[derive(Debug, Default)]
pub(crate) struct IndexStat {
    pub(crate) processed: usize,
    pub(crate) changed: usize,
    pub(crate) unchanged: usize,
}
