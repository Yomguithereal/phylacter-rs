use std::collections::{
    hash_map::{Entry, RandomState},
    HashMap,
};
use std::hash::{BuildHasher, Hash};
use std::num::NonZeroUsize;

#[derive(Debug, Clone)]
struct Node<V> {
    value: V,
    next: Option<NonZeroUsize>,
}

impl<V> Node<V> {
    pub fn new(value: V) -> Self {
        Self { value, next: None }
    }
}

#[derive(Debug, Clone)]
struct Pointers {
    head: usize,
    tail: usize,
}

/// An implementation of a MultiMap that amortizes allocations by storing
/// lists of values associated with a single key in linked lists backed by
/// a single arena.
#[derive(Debug, Clone)]
pub struct LinkedMultiHashMap<K, V, S = RandomState> {
    map: HashMap<K, Pointers, S>,
    nodes: Vec<Node<V>>,
}

impl<K, V> Default for LinkedMultiHashMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K, V> LinkedMultiHashMap<K, V> {
    pub fn new() -> Self {
        Self {
            map: HashMap::new(),
            nodes: Vec::new(),
        }
    }

    pub fn with_key_capacity(capacity: usize) -> Self {
        Self {
            map: HashMap::with_capacity(capacity),
            nodes: Vec::with_capacity(capacity),
        }
    }

    pub fn with_value_capacity(capacity: usize) -> Self {
        Self {
            map: HashMap::new(),
            nodes: Vec::with_capacity(capacity),
        }
    }
}

impl<K, V, S> LinkedMultiHashMap<K, V, S> {
    pub fn with_hasher(hash_builder: S) -> Self {
        Self {
            map: HashMap::with_hasher(hash_builder),
            nodes: Vec::new(),
        }
    }

    pub fn with_key_capacity_and_hasher(capacity: usize, hash_builder: S) -> Self {
        Self {
            map: HashMap::with_capacity_and_hasher(capacity, hash_builder),
            nodes: Vec::with_capacity(capacity),
        }
    }

    pub fn with_value_capacity_and_hashed(capacity: usize, hash_builder: S) -> Self {
        Self {
            map: HashMap::with_hasher(hash_builder),
            nodes: Vec::with_capacity(capacity),
        }
    }
}

pub struct GetIter<'s, V> {
    current: Option<usize>,
    nodes: &'s Vec<Node<V>>,
}

impl<'s, V> Iterator for GetIter<'s, V> {
    type Item = &'s V;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let i = self.current.take()?;
        let next = self.nodes.get(i)?.next;
        self.current = next.map(|next_i| next_i.get() - 1);

        Some(&self.nodes[i].value)
    }
}

pub struct GetIterMut<'s, V> {
    current: Option<usize>,
    nodes: &'s mut [Node<V>],
}

impl<'s, V> Iterator for GetIterMut<'s, V> {
    type Item = &'s mut V;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let i = self.current.take()?;
        let next = self.nodes.get(i)?.next;
        self.current = next.map(|next_i| next_i.get() - 1);

        // The linked lists built by `insert` contain each node at most once, so a
        // value yielded by an earlier call cannot alias this one. `GetIterMut`
        // also exclusively borrows the slice for its entire lifetime.
        unsafe { Some(&mut (*self.nodes.as_mut_ptr().add(i)).value) }
    }
}

impl<K: Eq + Hash, V, S: BuildHasher> LinkedMultiHashMap<K, V, S> {
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    #[inline]
    pub fn keys_len(&self) -> usize {
        self.map.len()
    }

    #[inline]
    pub fn values_len(&self) -> usize {
        self.nodes.len()
    }

    #[inline]
    pub fn reserve_keys(&mut self, additional: usize) {
        self.map.reserve(additional);
    }

    #[inline]
    pub fn reserve_values(&mut self, additional: usize) {
        self.nodes.reserve(additional);
    }

    #[inline]
    pub fn reserve_values_exact(&mut self, additional: usize) {
        self.nodes.reserve_exact(additional);
    }

    pub fn insert(&mut self, key: K, value: V) {
        let len = self.nodes.len();

        match self.map.entry(key) {
            Entry::Occupied(mut entry) => {
                let tail = &mut entry.get_mut().tail;
                let new_node = Node::new(value);
                self.nodes[*tail].next = Some(NonZeroUsize::new(len + 1).unwrap());
                *tail = len;
                self.nodes.push(new_node);
            }
            Entry::Vacant(entry) => {
                entry.insert(Pointers {
                    head: len,
                    tail: len,
                });
                self.nodes.push(Node::new(value));
            }
        };
    }

    #[inline]
    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.map.keys()
    }

    #[inline]
    pub fn get_iter(&self, key: &K) -> Option<GetIter<'_, V>> {
        let current = self.map.get(key)?.head;

        Some(GetIter {
            current: Some(current),
            nodes: &self.nodes,
        })
    }

    #[inline]
    pub fn get_iter_mut(&mut self, key: &K) -> Option<GetIterMut<'_, V>> {
        let current = self.map.get(key)?.head;

        Some(GetIterMut {
            current: Some(current),
            nodes: &mut self.nodes,
        })
    }

    #[inline]
    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.nodes.iter().map(|node| &node.value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_linked_multi_hash_map() {
        let mut map = LinkedMultiHashMap::new();

        assert!(map.is_empty());
        assert_eq!(map.keys_len(), 0);
        assert_eq!(map.values_len(), 0);

        map.insert("a", 1);
        map.insert("b", 1);
        map.insert("a", 2);
        map.insert("a", 3);
        map.insert("b", 2);
        map.insert("c", 1);

        assert!(!map.is_empty());
        assert_eq!(map.keys_len(), 3);
        assert_eq!(map.values_len(), 6);

        assert!(map.get_iter(&"d").is_none());
        assert_eq!(
            map.get_iter(&"a").unwrap().collect::<Vec<_>>(),
            vec![&1, &2, &3]
        );
        assert_eq!(
            map.get_iter(&"b").unwrap().collect::<Vec<_>>(),
            vec![&1, &2]
        );
        assert_eq!(map.get_iter(&"c").unwrap().collect::<Vec<_>>(), vec![&1]);

        for value in map.get_iter_mut(&"a").unwrap() {
            *value *= 10;
        }
        assert_eq!(
            map.get_iter(&"a").unwrap().collect::<Vec<_>>(),
            vec![&10, &20, &30]
        );
    }
}
