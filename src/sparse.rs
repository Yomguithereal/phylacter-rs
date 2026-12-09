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
    pub fn new(items: usize) -> Self {
        Self {
            sparse: vec![0; items],
            dense: vec![0; items],
            values: (0..items).map(|_| Default::default()).collect(),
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

#[derive(Debug)]
pub struct SparseQueueSet {
    sparse: Vec<usize>,
    dense: Vec<usize>,
    head: usize,
    len: usize,
}

impl SparseQueueSet {
    pub fn new(items: usize) -> Self {
        Self {
            sparse: vec![0; items],
            dense: vec![0; items],
            head: 0,
            len: 0,
        }
    }

    pub fn full(items: usize) -> Self {
        Self {
            sparse: (0..items).collect(),
            dense: (0..items).collect(),
            head: 0,
            len: items,
        }
    }

    #[inline]
    pub fn push_back(&mut self, index: usize) -> bool {
        if self.contains(index) {
            return false;
        }

        let dense_index = (self.head + self.len) % self.dense.len();
        self.dense[dense_index] = index;
        self.sparse[index] = dense_index;
        self.len += 1;

        true
    }

    #[inline]
    pub fn pop_front(&mut self) -> Option<usize> {
        if self.len == 0 {
            return None;
        }

        let index = self.dense[self.head];
        self.head = (self.head + 1) % self.dense.len();
        self.len -= 1;

        Some(index)
    }

    #[inline]
    fn contains(&self, index: usize) -> bool {
        let dense_index = self.sparse[index];

        self.len != 0
            && self.dense[dense_index] == index
            && (dense_index + self.dense.len() - self.head) % self.dense.len() < self.len
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basics() {
        let mut map = SparseMap::<&str>::new(3);

        assert_eq!(map.contains(0), false);

        map.insert(1, "one");

        assert_eq!(map.contains(1), true);
        assert_eq!(map.iter().collect::<Vec<_>>(), vec![(1, "one")]);
        assert_eq!(map.get(2), None);
        assert_eq!(map.get(1), Some("one"));
    }

    #[test]
    fn test_update() {
        let mut map = SparseMap::<f64>::new(3);

        map.update(2, |weight| *weight += 2.0);

        assert_eq!(map.iter().collect::<Vec<_>>(), vec![(2, 2.0)]);

        map.update(2, |weight| *weight += 5.0);

        assert_eq!(map.get(2), Some(7.0));
    }

    #[test]
    fn test_sparse_queue_set() {
        let mut queue = SparseQueueSet::new(4);

        assert_eq!(queue.pop_front(), None);
        assert!(queue.push_back(2));
        assert!(queue.push_back(0));
        assert!(!queue.push_back(2));

        assert_eq!(queue.pop_front(), Some(2));
        assert!(queue.push_back(3));
        assert_eq!(queue.pop_front(), Some(0));
        assert_eq!(queue.pop_front(), Some(3));
        assert_eq!(queue.pop_front(), None);

        assert!(queue.push_back(2));
        assert_eq!(queue.pop_front(), Some(2));
    }

    #[test]
    fn test_sparse_queue_set_full() {
        let mut queue = SparseQueueSet::full(4);

        assert_eq!(queue.pop_front(), Some(0));
        assert!(!queue.push_back(2));
        assert_eq!(queue.pop_front(), Some(1));
    }
}
