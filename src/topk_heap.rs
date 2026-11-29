use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;

use crate::cmp::Arbitrary;

/// A specialized heap scoring items and logically reversed so it that can be
/// used to find top k items in a stream efficiently
///
/// Note that item order is unstable.
#[derive(Clone, Debug)]
pub struct TopKHeap<T> {
    k: usize,
    heap: BinaryHeap<Reverse<T>>,
}

impl<T: Ord> TopKHeap<T> {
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
    pub fn len(&self) -> usize {
        self.heap.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.heap.is_empty()
    }

    #[inline]
    pub fn clear(&mut self) {
        self.heap.clear();
    }

    #[inline]
    pub fn push(&mut self, item: T) -> bool {
        let heap = &mut self.heap;

        if heap.len() < self.k {
            heap.push(Reverse(item));

            return true;
        } else {
            let mut worst = heap.peek_mut().unwrap();

            if item > worst.0 {
                *worst = Reverse(item);
                return true;
            }
        }

        false
    }

    pub fn into_sorted_vec(mut self) -> Vec<T> {
        let l = self.heap.len();

        let mut items = Vec::with_capacity(l);
        let uninit = items.spare_capacity_mut();

        let mut i: usize = l;

        while let Some(Reverse(item)) = self.heap.pop() {
            i -= 1;
            uninit[i].write(item);
        }

        unsafe {
            items.set_len(l);
        }

        items
    }

    pub fn merge(&mut self, other: Self) {
        assert!(self.k == other.k);

        for Reverse(item) in other.heap {
            self.push(item);
        }
    }
}

impl<T: Ord + Clone> TopKHeap<T> {
    pub fn push_and_clone_into(&mut self, item: &T) -> bool {
        let heap = &mut self.heap;

        if heap.len() < self.k {
            heap.push(Reverse(item.clone()));

            return true;
        } else {
            let mut worst = heap.peek_mut().unwrap();

            if item > &worst.0 {
                item.clone_into(&mut worst.0);
                return true;
            }
        }

        false
    }
}

/// A specialized heap scoring items associated with an arbitrary payload and
/// logically reversed so it that can be used to find top k items in a stream
/// efficiently
///
/// Note that item order is unstable.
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
    pub fn len(&self) -> usize {
        self.heap.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.heap.is_empty()
    }

    #[inline]
    pub fn clear(&mut self) {
        self.heap.clear();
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
            let mut worst = heap.peek_mut().unwrap();

            if item > worst.0 .0 {
                *worst = (Reverse(item), Arbitrary(callback()));
                return true;
            }
        }

        false
    }

    #[inline]
    pub fn push(&mut self, item: T, value: V) -> bool {
        self.push_with(item, || value)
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
            let mut worst = heap.peek_mut().unwrap();

            if item > worst.0 .0 {
                worst.0 = Reverse(item);
                value.clone_into(&mut worst.1 .0);
                return true;
            }
        }

        false
    }
}

/// A specialized heap scoring items associated with an arbitrary payload and
/// logically reversed so it that can be used to find top k items in a stream
/// efficiently, all while optionally keeping track of items tied for last position.
///
/// This heap tracks ties in a separate allocation rather than in the heap directly
/// to avoid a O(n * log n) worst case.
///
/// Note that item order, in ties or not, is unstable.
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
    pub fn is_empty(&self) -> bool {
        self.len() == 0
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
            let mut worst = heap.peek_mut().unwrap();

            match item.cmp(&worst.0 .0) {
                Ordering::Equal => {
                    if let Some(ties) = &mut self.ties {
                        ties.push((item, callback()));
                        return true;
                    }
                }
                Ordering::Greater => {
                    let worst_item = std::mem::replace(&mut worst.0, Reverse(item));
                    let worst_value = std::mem::replace(&mut worst.1, Arbitrary(callback()));

                    drop(worst);

                    if let Some(ties) = &mut self.ties {
                        if worst_item.0 == self.heap.peek().unwrap().0 .0 {
                            ties.push((worst_item.0, worst_value.0));
                        } else {
                            ties.clear();
                        }
                    }

                    return true;
                }
                Ordering::Less => (),
            };
        }

        false
    }

    #[inline]
    pub fn push(&mut self, item: T, value: V) -> bool {
        self.push_with(item, || value)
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

        unsafe {
            items.set_len(hl);
        }

        if let Some(ties) = self.ties {
            for t in ties {
                items.push(t);
            }
        }

        items
    }

    pub fn merge(&mut self, other: Self) {
        assert!(self.k == other.k && self.ties.is_some() == other.ties.is_some());

        for (Reverse(item), Arbitrary(value)) in other.heap {
            self.push(item, value);
        }

        if let Some(ties) = other.ties {
            for (item, value) in ties {
                self.push(item, value);
            }
        }
    }

    #[inline(always)]
    pub fn pop(&mut self) -> Option<(T, V)> {
        self.heap
            .pop()
            .map(|(Reverse(item), Arbitrary(value))| (item, value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_topkheap_push() {
        let mut heap = TopKHeap::new(2);
        heap.push(1);
        heap.push(2);
        heap.push(3);

        assert_eq!(heap.clone().into_sorted_vec(), vec![3, 2]);
    }

    #[test]
    fn test_topkheap_push_and_clone_into() {
        let mut heap: TopKHeap<String> = TopKHeap::new(2);
        heap.push_and_clone_into(&"ccc".to_string());
        heap.push_and_clone_into(&"bbb".to_string());
        heap.push_and_clone_into(&"aaa".to_string());

        assert_eq!(
            heap.clone().into_sorted_vec(),
            vec!["ccc".to_string(), "bbb".to_string()]
        );
    }

    #[test]
    fn test_topkheapmap_push() {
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
    fn test_topkheapmap_push_with() {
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
    fn test_topkheapmap_push_and_clone_into() {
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
    fn test_topkheapmap_with_ties() {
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
    fn test_topkheapmap_with_ties_special_order() {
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

    #[test]
    fn test_topkheapmap_with_ties_cutoff() {
        let mut heap = TopKHeapMapWithTies::new(2, true);

        heap.push_with(2, || "two-a");
        heap.push_with(2, || "two-b");
        heap.push_with(2, || "two-c");
        heap.push_with(3, || "three");

        assert_eq!(
            heap.into_sorted_vec(),
            vec![(3, "three"), (2, "two-b"), (2, "two-c"), (2, "two-a"),]
        );
    }

    #[test]
    fn test_topkheapmap_merge_with_ties() {
        let mut heap1 = TopKHeapMapWithTies::new(2, true);
        heap1.push(2, "one");
        heap1.push(3, "two");

        let mut heap2 = TopKHeapMapWithTies::new(2, true);
        heap2.push(2, "three");
        heap2.push(2, "four");
        heap2.push(2, "five");

        heap1.merge(heap2);

        assert_eq!(
            heap1.clone().into_sorted_vec(),
            vec![
                (3, "two"),
                (2, "one"),
                (2, "three"),
                (2, "four"),
                (2, "five")
            ]
        );

        heap1.push(4, "six");

        assert_eq!(heap1.into_sorted_vec(), vec![(4, "six"), (3, "two")]);
    }
}
