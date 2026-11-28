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
    last_entry_index: &'a mut Option<usize>,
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
}

impl<K, V> Drop for OccupiedEntry<'_, K, V> {
    #[inline(always)]
    fn drop(&mut self) {
        use OccupiedEntryKind::*;

        let i = match &self.kind {
            Regular(inner) => inner.index(),
            Indexed(inner) => inner.index(),
        };

        *self.last_entry_index = Some(i);
    }
}

pub struct VacantEntry<'a, K, V> {
    last_entry_index: &'a mut Option<usize>,
    inner: InnerVacantEntry<'a, K, V>,
}

impl<'a, K, V> VacantEntry<'a, K, V> {
    #[inline(always)]
    pub fn insert(self, value: V) -> &'a mut V {
        *self.last_entry_index = Some(self.inner.index());
        self.inner.insert(value)
    }
}

pub enum Entry<'a, K, V> {
    Occupied(OccupiedEntry<'a, K, V>),
    Vacant(VacantEntry<'a, K, V>),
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

impl<K: Eq + Hash, V, S: BuildHasher> MRUIndexMap<K, V, S> {
    // TODO: possibility to pass key by ref if implements Clone
    pub fn entry(&mut self, key: K) -> Entry<'_, K, V> {
        if let Some(i) = self.last_entry_index {
            if self.inner.get_index(i).unwrap().0 == &key {
                let indexed_entry = self.inner.get_index_entry(i).unwrap();
                return Entry::Occupied(OccupiedEntry {
                    last_entry_index: &mut self.last_entry_index,
                    kind: OccupiedEntryKind::Indexed(indexed_entry),
                });
            }
        }

        let entry = self.inner.entry(key);

        match entry {
            InnerEntry::Occupied(occupied_entry) => Entry::Occupied(OccupiedEntry {
                last_entry_index: &mut self.last_entry_index,
                kind: OccupiedEntryKind::Regular(occupied_entry),
            }),
            InnerEntry::Vacant(vacant_entry) => Entry::Vacant(VacantEntry {
                last_entry_index: &mut self.last_entry_index,
                inner: vacant_entry,
            }),
        }
    }

    #[inline(always)]
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let (i, previous_value) = self.inner.insert_full(key, value);
        self.last_entry_index = Some(i);
        previous_value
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

        assert_eq!(map.last_entry_index, Some(0));
        assert_eq!(map.insert("two", 2), None);
        assert_eq!(map.last_entry_index, Some(1));

        match map.entry("one") {
            Entry::Occupied(mut entry) => {
                *entry.get_mut() = 5;
            }
            _ => unreachable!(),
        };

        assert_eq!(map.get(&"one"), Some(&5));
        assert_eq!(map.last_entry_index, Some(0));

        assert!(
            matches!(map.entry("one"), Entry::Occupied(entry) if matches!(&entry.kind, OccupiedEntryKind::Indexed(_)))
        )
    }
}
