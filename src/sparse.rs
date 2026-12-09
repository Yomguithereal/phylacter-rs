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
        if let Some(current_value) = self.get_mut(index) {
            *current_value = value;
            return;
        }

        self.dense[self.len] = index;
        self.sparse[index] = self.len;
        self.values[self.len] = value;
        self.len += 1;
    }

    pub fn update<F>(&mut self, index: usize, callback: F)
    where
        F: FnOnce(&mut V),
    {
        if let Some(current_value) = self.get_mut(index) {
            callback(current_value);
            return;
        }

        let mut value = Default::default();
        callback(&mut value);

        self.dense[self.len] = index;
        self.sparse[index] = self.len;
        self.values[self.len] = value;
        self.len += 1;
    }

    #[inline]
    fn get_mut(&mut self, index: usize) -> Option<&mut V> {
        let dense_index = self.sparse[index];

        if dense_index < self.len && self.dense[dense_index] == index {
            Some(&mut self.values[dense_index])
        } else {
            None
        }
    }

    #[inline]
    pub fn get(&self, index: usize) -> Option<V> {
        let dense_index = self.sparse[index];

        if dense_index < self.len && self.dense[dense_index] == index {
            Some(self.values[dense_index])
        } else {
            None
        }
    }

    #[inline]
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
        assert_eq!(map.get(2), None);
        assert_eq!(map.get(1), Some("one"));
    }

    #[test]
    fn test_update() {
        let mut map = SparseMap::<f64>::with_capacity(3);

        map.update(2, |weight| *weight += 2.0);

        assert_eq!(map.iter().collect::<Vec<_>>(), vec![(2, 2.0)]);

        map.update(2, |weight| *weight += 5.0);

        assert_eq!(map.get(2), Some(7.0));
    }
}
