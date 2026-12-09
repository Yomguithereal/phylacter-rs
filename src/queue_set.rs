/// A queue implementation that does not allow duplicate items.
///
/// It is implemented as a ring buffer combined with a bitset.
#[derive(Debug)]
pub struct QueueSet {
    queue: Vec<usize>,
    queued: Vec<usize>,
    head: usize,
    len: usize,
}

impl QueueSet {
    const WORD_BITS: usize = usize::BITS as usize;
    const WORD_SHIFT: u32 = usize::BITS.trailing_zeros();
    const WORD_MASK: usize = Self::WORD_BITS - 1;

    pub fn new(items: usize) -> Self {
        let words = (items >> Self::WORD_SHIFT) + usize::from(items & Self::WORD_MASK != 0);

        Self {
            queue: vec![0; items],
            queued: vec![0; words],
            head: 0,
            len: 0,
        }
    }

    pub fn full(items: usize) -> Self {
        let words = (items >> Self::WORD_SHIFT) + usize::from(items & Self::WORD_MASK != 0);

        Self {
            queue: (0..items).collect(),
            queued: vec![usize::MAX; words],
            head: 0,
            len: items,
        }
    }

    pub fn push_back(&mut self, index: usize) -> bool {
        if self.is_queued(index) {
            return false;
        }

        let capacity = self.queue.len();

        let tail = if self.len < capacity - self.head {
            self.head + self.len
        } else {
            self.len - (capacity - self.head)
        };

        self.queue[tail] = index;
        self.set_queued(index);
        self.len += 1;

        true
    }

    pub fn pop_front(&mut self) -> Option<usize> {
        if self.len == 0 {
            return None;
        }

        let index = self.queue[self.head];
        self.clear_queued(index);

        self.head += 1;
        if self.head == self.queue.len() {
            self.head = 0;
        }

        self.len -= 1;

        Some(index)
    }

    #[inline]
    fn is_queued(&self, index: usize) -> bool {
        let word = index >> Self::WORD_SHIFT;
        let mask = 1 << (index & Self::WORD_MASK);

        self.queued[word] & mask != 0
    }

    #[inline]
    fn set_queued(&mut self, index: usize) {
        let word = index >> Self::WORD_SHIFT;
        let mask = 1 << (index & Self::WORD_MASK);

        self.queued[word] |= mask;
    }

    #[inline]
    fn clear_queued(&mut self, index: usize) {
        let word = index >> Self::WORD_SHIFT;
        let mask = 1 << (index & Self::WORD_MASK);

        self.queued[word] &= !mask;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basics() {
        let mut queue = QueueSet::new(4);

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
    fn test_full() {
        let mut queue = QueueSet::full(4);

        assert_eq!(queue.pop_front(), Some(0));
        assert!(!queue.push_back(2));
        assert_eq!(queue.pop_front(), Some(1));
    }
}
