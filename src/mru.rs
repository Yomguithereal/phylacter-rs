use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hash};

use indexmap::{
    map::{
        Entry as InnerEntry, IndexedEntry, OccupiedEntry as InnerOccupiedEntry,
        VacantEntry as InnerVacantEntry,
    },
    IndexMap,
};

pub enum OccupiedEntryKind<'a, K, V> {
    Regular(InnerOccupiedEntry<'a, K, V>),
    Indexed(IndexedEntry<'a, K, V>),
}

pub struct OccupiedEntry<'a, K, V> {
    mru_index: &'a mut Option<usize>,
    kind: OccupiedEntryKind<'a, K, V>,
}

impl<K, V> OccupiedEntry<'_, K, V> {
    #[inline(always)]
    pub fn get_mut(&mut self) -> &mut V {
        use OccupiedEntryKind::*;

        match &mut self.kind {
            Regular(inner) => inner.get_mut(),
            Indexed(inner) => inner.get_mut(),
        }
    }

    #[inline(always)]
    pub fn index(&self) -> usize {
        use OccupiedEntryKind::*;

        match &self.kind {
            Regular(inner) => inner.index(),
            Indexed(inner) => inner.index(),
        }
    }
}

impl<K, V> Drop for OccupiedEntry<'_, K, V> {
    #[inline(always)]
    fn drop(&mut self) {
        *self.mru_index = Some(self.index());
    }
}

pub struct VacantEntry<'a, K, V> {
    mru_index: &'a mut Option<usize>,
    inner: InnerVacantEntry<'a, K, V>,
}

impl<'a, K, V> VacantEntry<'a, K, V> {
    #[inline(always)]
    pub fn insert(self, value: V) -> &'a mut V {
        *self.mru_index = Some(self.inner.index());
        self.inner.insert(value)
    }
}

pub enum Entry<'a, K, V> {
    Occupied(OccupiedEntry<'a, K, V>),
    Vacant(VacantEntry<'a, K, V>),
}

/// A specialized [`IndexMap`] wrapper that tracks the most recently used key
/// so it can efficiently process runs of a same key.
#[derive(Debug, Clone)]
pub struct MRUIndexMap<K, V, S = RandomState> {
    inner: IndexMap<K, V, S>,
    mru_index: Option<usize>,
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
            mru_index: None,
        }
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            inner: IndexMap::with_capacity(capacity),
            mru_index: None,
        }
    }
}

impl<K, V, S> MRUIndexMap<K, V, S> {
    pub fn with_hasher(hash_builder: S) -> Self {
        Self {
            inner: IndexMap::with_hasher(hash_builder),
            mru_index: None,
        }
    }

    pub fn with_capacity_and_hasher(capacity: usize, hash_builder: S) -> Self {
        Self {
            inner: IndexMap::with_capacity_and_hasher(capacity, hash_builder),
            mru_index: None,
        }
    }
}

impl<K: Eq + Hash, V, S: BuildHasher> MRUIndexMap<K, V, S> {
    #[inline(always)]
    pub fn len(&self) -> usize {
        self.inner.len()
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    // TODO: possibility to pass key by ref if implements Clone
    pub fn entry(&mut self, key: K) -> Entry<'_, K, V> {
        if let Some(i) = self.mru_index {
            if self.inner.get_index(i).unwrap().0 == &key {
                let indexed_entry = self.inner.get_index_entry(i).unwrap();
                return Entry::Occupied(OccupiedEntry {
                    mru_index: &mut self.mru_index,
                    kind: OccupiedEntryKind::Indexed(indexed_entry),
                });
            }
        }

        let entry = self.inner.entry(key);

        match entry {
            InnerEntry::Occupied(occupied_entry) => Entry::Occupied(OccupiedEntry {
                mru_index: &mut self.mru_index,
                kind: OccupiedEntryKind::Regular(occupied_entry),
            }),
            InnerEntry::Vacant(vacant_entry) => Entry::Vacant(VacantEntry {
                mru_index: &mut self.mru_index,
                inner: vacant_entry,
            }),
        }
    }

    #[inline(always)]
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let (i, previous_value) = self.inner.insert_full(key, value);
        self.mru_index = Some(i);
        previous_value
    }

    pub fn insert_with<F>(&mut self, key: K, callback: F) -> &mut V
    where
        F: FnOnce() -> V,
    {
        if let Entry::Vacant(entry) = self.entry(key) {
            entry.insert(callback());
        }

        let i = self.mru_index.unwrap();

        &mut self.inner.as_mut_slice()[i]
    }

    #[inline(always)]
    pub fn get(&self, key: &K) -> Option<&V> {
        self.inner.get(key)
    }

    #[inline(always)]
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.inner.iter()
    }

    #[inline(always)]
    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&K, &mut V)> {
        self.inner.iter_mut()
    }

    #[inline(always)]
    pub fn into_values(self) -> impl Iterator<Item = V> {
        self.inner.into_values()
    }
}

impl<K, V, S> IntoIterator for MRUIndexMap<K, V, S> {
    type IntoIter = indexmap::map::IntoIter<K, V>;
    type Item = (K, V);

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter {
        self.inner.into_iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_entry() {
        let mut map: MRUIndexMap<&str, usize> = MRUIndexMap::new();

        match map.entry("one") {
            Entry::Vacant(entry) => {
                entry.insert(1);
            }
            _ => unreachable!(),
        };

        assert_eq!(map.mru_index, Some(0));
        assert_eq!(map.insert("two", 2), None);
        assert_eq!(map.mru_index, Some(1));

        match map.entry("one") {
            Entry::Occupied(mut entry) => {
                *entry.get_mut() = 5;
            }
            _ => unreachable!(),
        };

        assert_eq!(map.get(&"one"), Some(&5));
        assert_eq!(map.mru_index, Some(0));

        assert!(
            matches!(map.entry("one"), Entry::Occupied(entry) if matches!(&entry.kind, OccupiedEntryKind::Indexed(_)))
        )
    }
}
