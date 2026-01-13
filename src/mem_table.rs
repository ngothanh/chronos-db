use anyhow::Result;
use bytes::Bytes;
use crossbeam_skiplist::SkipMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use wal::Wal;

pub struct MemTable {
    map: Arc<SkipMap<Bytes, Bytes>>,
    pub wal: Option<Wal>,
    id: usize,
    approximate_size: Arc<AtomicUsize>,
}

impl MemTable {
    pub(crate) fn create_with_wal(p0: usize, p1: &PathBuf) -> Result<Self> {
        todo!()
    }

    pub fn create(id: usize) -> Self {
        Self {
            id,
            map: Arc::new(SkipMap::new()),
            wal: None,
            approximate_size: Arc::new(AtomicUsize::new(0)),
        }
    }

    pub fn get(&self, key: &[u8]) -> Option<Bytes> {
        self.map.get(key).map(|v| v.value().clone())
    }

    pub fn get_non_deleted(&self, key: &[u8]) -> Option<Bytes> {
        if let Some(value) = self.get(key) {
            if !value.is_empty() {
                return Some(value);
            }
        }
        None
    }

    pub fn put(&self, key: &[u8], value: &[u8]) -> Result<()> {
        let key_bytes = Bytes::copy_from_slice(key);
        let value_bytes = Bytes::copy_from_slice(value);
        let new_size = key_bytes.len() + value_bytes.len();
        self.map.insert(key_bytes, value_bytes);
        self.approximate_size.fetch_add(new_size, Ordering::Relaxed);

        Ok(())
    }

    pub fn approximate_size(&self) -> usize {
        self.approximate_size.load(Ordering::Relaxed)
    }
}
