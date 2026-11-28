use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hash};

use indexmap::{
    map::{Entry, IndexedEntry},
    IndexMap,
};

pub enum MRUEntry<'a, K, V> {
    Regular(Entry<'a, K, V>),
    Indexed(IndexedEntry<'a, K, V>),
}

/// A specialized [`IndexMap`] wrapper that tracks the last inserted key so it
/// can process runs of insertions of a same keys more efficiently.
#[derive(Debug, Clone)]
pub struct MRUIndexMap<K, V, S = RandomState> {
    inner: IndexMap<K, V, S>,
    last_entry_index: Option<usize>,
}

impl<K, V> Default for MRUIndexMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K, V> MRUIndexMap<K, V> {
    pub fn new() -> Self {
        Self {
            inner: IndexMap::new(),
            last_entry_index: None,
        }
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            inner: IndexMap::with_capacity(capacity),
            last_entry_index: None,
        }
    }
}

impl<K, V, S> MRUIndexMap<K, V, S> {
    pub fn with_hasher(hash_builder: S) -> Self {
        Self {
            inner: IndexMap::with_hasher(hash_builder),
            last_entry_index: None,
        }
    }

    pub fn with_capacity_and_hasher(capacity: usize, hash_builder: S) -> Self {
        Self {
            inner: IndexMap::with_capacity_and_hasher(capacity, hash_builder),
            last_entry_index: None,
        }
    }
}

// TODO: possibility to pass key by ref if implements Clone
impl<K: Eq + Hash, V, S: BuildHasher> MRUIndexMap<K, V, S> {
    #[inline]
    pub fn entry(&mut self, key: K) -> MRUEntry<'_, K, V> {
        if let Some(i) = self.last_entry_index {
            if self.inner.get_index(i).unwrap().0 == &key {
                return MRUEntry::Indexed(self.inner.get_index_entry(i).unwrap());
            }
        }

        MRUEntry::Regular(self.inner.entry(key))
    }
}
