/// Implementation of data structures revolving around the concept of a
/// "Sparse Set", as famously described here:
/// [https://research.swtch.com/sparse](https://research.swtch.com/sparse)
pub struct SparseMap<V> {
    sparse: Vec<usize>,
    dense: Vec<usize>,
    len: usize,
    values: Vec<V>,
}

// TODO: force Copy?

impl<V> SparseMap<V> {
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            sparse: vec![0; capacity],
            dense: vec![0; capacity],
            len: 0,
            values: Vec::with_capacity(capacity),
        }
    }

    // Only `O(1)` if `T` is not [`Drop`], nor heap-allocated.
    // NOTE: we could have a version of this method that does not clear memory.
    #[inline]
    pub fn clear(&mut self) {
        self.len = 0;
        self.values.clear();
    }

    #[inline(always)]
    pub fn contains(&self, index: usize) -> bool {
        index < self.len && self.dense[self.sparse[index]] == index
    }

    // TODO: this will panic if we are out-of-bounds
    pub fn insert(&mut self, index: usize, value: V) {
        if self.contains(index) {
            self.values[index] = value;
            return;
        }

        self.dense[self.len] = index;
        self.sparse[index] = self.len;
        self.values[self.len] = value;
        self.len += 1;
    }

    pub fn iter(&self) -> impl Iterator<Item = (usize, &V)> {
        self.dense
            .iter()
            .copied()
            .zip(self.values.iter())
            .take(self.len)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basics() {
        let mut map = SparseMap::<&str>::with_capacity(3);

        assert_eq!(map.contains(0), false);

        map.insert(1, "one");

        assert_eq!(map.contains(1), true);
        assert_eq!(map.iter().collect::<Vec<_>>(), vec![(1, &"one")]);
    }
}
