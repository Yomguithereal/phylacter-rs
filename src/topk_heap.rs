use std::cmp::{Ordering, Reverse};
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

/// A specialized heap, logically reversed, that can be used to store top k items,
/// while optionally keeping track of ties for last.
#[derive(Clone, Debug)]
pub struct TopKHeapMapWithTies<T, V> {
    k: usize,
    heap: BinaryHeap<(Reverse<T>, Arbitrary<V>)>,
    ties: Option<Vec<(T, V)>>,
}

impl<T: Ord, V> TopKHeapMapWithTies<T, V> {
    #[inline]
    pub fn new(k: usize, ties: bool) -> Self {
        assert!(k > 0);

        Self {
            k,
            heap: BinaryHeap::with_capacity(k),
            ties: ties.then(Vec::new),
        }
    }

    #[inline(always)]
    pub fn k(&self) -> usize {
        self.k
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.heap.len() + self.ties.as_ref().map(|ties| ties.len()).unwrap_or(0)
    }

    #[inline]
    pub fn clear(&mut self) {
        self.heap.clear();

        if let Some(ties) = &mut self.ties {
            ties.clear();
        }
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
            let worst_item = heap.peek().unwrap();

            match item.cmp(&worst_item.0 .0) {
                Ordering::Greater => {
                    let mut worst_item_popped = heap.pop().unwrap();

                    heap.push((Reverse(item), Arbitrary(callback())));

                    if let Some(ties) = &mut self.ties {
                        ties.clear();
                    }

                    if worst_item_popped.0 .0 == heap.peek().unwrap().0 .0 {
                        std::mem::swap(&mut heap.peek_mut().unwrap().1, &mut worst_item_popped.1);

                        if let Some(ties) = &mut self.ties {
                            ties.push((worst_item_popped.0 .0, worst_item_popped.1 .0));
                        }
                    }

                    return true;
                }
                Ordering::Equal => {
                    if let Some(ties) = &mut self.ties {
                        ties.push((item, callback()));
                        return true;
                    }

                    return false;
                }
                _ => (),
            };
        }

        false
    }

    pub fn into_sorted_vec(mut self) -> Vec<(T, V)> {
        let l = self.len();
        let hl = self.heap.len();

        let mut items = Vec::with_capacity(l);
        let uninit = items.spare_capacity_mut();

        let mut i: usize = hl;

        while let Some((Reverse(item), Arbitrary(value))) = self.heap.pop() {
            i -= 1;
            uninit[i].write((item, value));
        }

        i = hl;

        if let Some(ties) = self.ties {
            for pair in ties {
                uninit[i].write(pair);
                i += 1;
            }
        }

        unsafe {
            items.set_len(l);
        }

        items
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

    #[test]
    fn test_with_ties() {
        let mut heap = TopKHeapMapWithTies::new(2, true);
        heap.push_with(1, || "one");
        heap.push_with(2, || "two");
        heap.push_with(3, || "three");

        assert_eq!(
            heap.clone().into_sorted_vec(),
            vec![(3, "three"), (2, "two")]
        );

        // Final ties
        let mut heap = TopKHeapMapWithTies::new(2, true);
        heap.push_with(1, || "one");
        heap.push_with(2, || "two");
        heap.push_with(3, || "three");
        heap.push_with(2, || "four");
        heap.push_with(2, || "five");

        assert_eq!(
            heap.clone().into_sorted_vec(),
            vec![(3, "three"), (2, "two"), (2, "four"), (2, "five")]
        );
    }

    #[test]
    fn test_with_ties_special_order() {
        let mut heap = TopKHeapMapWithTies::new(2, true);
        heap.push_with(1, || "one");
        heap.push_with(2, || "two");
        heap.push_with(2, || "three");
        heap.push_with(3, || "four");

        assert_eq!(
            heap.clone().into_sorted_vec(),
            vec![(3, "four"), (2, "two"), (2, "three")]
        );
    }
}
