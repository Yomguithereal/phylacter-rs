/// Implementation of data structures revolving around the concept of a
/// "Sparse Set", as famously described here:
/// [https://research.swtch.com/sparse](https://research.swtch.com/sparse)
#[derive(Debug)]
pub struct SparseMap<V: Default + Copy> {
    sparse: Vec<usize>,
    dense: Vec<usize>,
    values: Vec<V>,
    len: usize,
}

impl<V: Default + Copy> SparseMap<V> {
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            sparse: vec![0; capacity],
            dense: vec![0; capacity],
            values: (0..capacity).map(|_| Default::default()).collect(),
            len: 0,
        }
    }

    #[inline(always)]
    pub fn clear(&mut self) {
        self.len = 0;
    }

    #[inline(always)]
    pub fn contains(&self, index: usize) -> bool {
        let dense_index = self.sparse[index];
        dense_index < self.len && self.dense[dense_index] == index
    }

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

    pub fn iter(&self) -> impl Iterator<Item = (usize, V)> + '_ {
        self.dense
            .iter()
            .copied()
            .zip(self.values.iter().copied())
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
        assert_eq!(map.iter().collect::<Vec<_>>(), vec![(1, "one")]);
    }
}
