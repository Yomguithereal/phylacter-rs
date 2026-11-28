use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::cmp::Arbitrary;

/// A specialized heap, logically reversed, that can be used to store top k items.
#[derive(Clone, Debug)]
pub struct TopKHeapMap<T, V> {
    k: usize,
    heap: BinaryHeap<(Reverse<T>, Arbitrary<V>)>,
}

impl<T: Ord, V> TopKHeapMap<T, V> {
    #[inline]
    pub fn new(k: usize) -> Self {
        assert!(k > 0);

        Self {
            k,
            heap: BinaryHeap::with_capacity(k),
        }
    }

    #[inline(always)]
    pub fn k(&self) -> usize {
        self.k
    }

    #[inline]
    pub fn clear(&mut self) {
        self.heap.clear();
    }

    pub fn push(&mut self, item: T, value: V) -> bool {
        let heap = &mut self.heap;

        if heap.len() < self.k {
            heap.push((Reverse(item), Arbitrary(value)));

            return true;
        } else {
            let mut worst_item = heap.peek_mut().unwrap();

            if item > worst_item.0 .0 {
                *worst_item = (Reverse(item), Arbitrary(value));
                return true;
            }
        }

        false
    }

    pub fn push_with<F>(&mut self, item: T, callback: F) -> bool
    where
        F: FnOnce() -> V,
    {
        let heap = &mut self.heap;

        if heap.len() < self.k {
            heap.push((Reverse(item), Arbitrary(callback())));

            return true;
        } else {
            let mut worst_item = heap.peek_mut().unwrap();

            if item > worst_item.0 .0 {
                *worst_item = (Reverse(item), Arbitrary(callback()));
                return true;
            }
        }

        false
    }

    pub fn into_sorted_vec(mut self) -> Vec<(T, V)> {
        let l = self.heap.len();

        let mut items = Vec::with_capacity(l);
        let uninit = items.spare_capacity_mut();

        let mut i: usize = l;

        while let Some((Reverse(item), Arbitrary(value))) = self.heap.pop() {
            i -= 1;
            uninit[i].write((item, value));
        }

        unsafe {
            items.set_len(l);
        }

        items
    }

    pub fn merge(&mut self, other: Self) {
        assert!(self.k == other.k);

        for (Reverse(item), Arbitrary(value)) in other.heap {
            self.push(item, value);
        }
    }
}

impl<T: Ord, V: Clone> TopKHeapMap<T, V> {
    pub fn push_and_clone_into(&mut self, item: T, value: &V) -> bool {
        let heap = &mut self.heap;

        if heap.len() < self.k {
            heap.push((Reverse(item), Arbitrary(value.clone())));

            return true;
        } else {
            let mut worst_item = heap.peek_mut().unwrap();

            if item > worst_item.0 .0 {
                worst_item.0 = Reverse(item);
                value.clone_into(&mut worst_item.1 .0);
                return true;
            }
        }

        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_push() {
        let mut heap = TopKHeapMap::new(2);
        heap.push(1, "one");
        heap.push(2, "two");
        heap.push(3, "three");

        assert_eq!(
            heap.clone().into_sorted_vec(),
            vec![(3, "three"), (2, "two")]
        );
    }

    #[test]
    fn test_push_with() {
        let mut heap = TopKHeapMap::new(2);
        heap.push_with(1, || "one");
        heap.push_with(2, || "two");
        heap.push_with(3, || "three");

        assert_eq!(
            heap.clone().into_sorted_vec(),
            vec![(3, "three"), (2, "two")]
        );
    }

    #[test]
    fn test_push_and_clone_into() {
        let mut heap = TopKHeapMap::<usize, String>::new(2);
        heap.push_and_clone_into(1, &"one".to_string());
        heap.push_and_clone_into(2, &"two".to_string());
        heap.push_and_clone_into(3, &"three".to_string());

        assert_eq!(
            heap.clone().into_sorted_vec(),
            vec![(3, "three".to_string()), (2, "two".to_string())]
        );
    }
}
