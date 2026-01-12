use block::Block;
use bytes::Bytes;
use mem_table::MemTable;
use moka::Equivalent;
use parking_lot::{Mutex, RwLock};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicUsize;
use std::sync::Arc;
use table::SsTable;
use wal::Wal;

pub type BlockCache = moka::sync::Cache<(usize, usize), Arc<Block>>;

pub struct LsmStorageState {
    pub mem_table: Arc<MemTable>,
    pub immutable_mem_tables: Vec<Arc<MemTable>>,
    pub wal: Option<Wal>,
    pub sstables: HashMap<usize, Arc<SsTable>>,
    pub l0_sstables: Vec<usize>,
    pub levels: Vec<(usize, Vec<usize>)>,
}

pub struct LsmStorageInner {
    pub(crate) state: Arc<RwLock<Arc<LsmStorageState>>>,
    pub(crate) stateLock: Arc<RwLock<()>>,
    path: PathBuf,
    next_sst_id: AtomicUsize,
    pub(crate) options: Arc<LsmStorageOptions>,
    pub(crate) compaction_filters: Arc<Mutex<Vec<CompactionFilter>>>,
}

impl LsmStorageState {
    pub fn create(options: LsmStorageOptions) -> Self {
        Self {
            mem_table: Arc::new(MemTable::create(0)),
            immutable_mem_tables: Vec::new(),
            wal: None,
            sstables: HashMap::new(),
            l0_sstables: Vec::new(),
            levels: Vec::new(),
        }
    }
}

impl LsmStorageInner {
    pub fn get(&self, _key: &[u8]) -> anyhow::Result<Option<Bytes>> {
        let snapshot = {
            let guard = self.state.read();
            Arc::clone(&guard)
        };
        if let Some(value) = snapshot.mem_table.get_non_deleted(_key) {
            return Ok(Some(value));
        }
        for immutable_mem_table in snapshot.immutable_mem_tables.iter() {
            if let Some(value) = immutable_mem_table.get_non_deleted(_key) {
                return Ok(Some(value));
            }
        }
        Ok(None)
    }

    pub fn put(&self, _key: &[u8], _value: &[u8]) -> anyhow::Result<()> {
        unimplemented!()
    }

    pub fn delete(&self, _key: &[u8]) -> anyhow::Result<()> {
        unimplemented!()
    }
}

#[derive(Clone, Debug)]
pub enum CompactionFilter {
    Prefix(Bytes),
}

#[derive(Debug, Clone)]
pub struct LsmStorageOptions {
    pub block_size: usize,
    pub target_sst_size: usize,
    pub num_memtable_limit: usize,
    pub compaction_options: CompactionOptions,
    pub enable_wal: bool,
    pub serializable: bool,
}

#[derive(Debug, Clone)]
pub enum CompactionOptions {
    NoCompaction,
}
