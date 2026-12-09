// References:
//  - http://yomguithereal.github.io/posts/contiguous-range-set
//  - https://github.com/medialab/casanova/blob/master/casanova/contiguous_range_set.py
use std::ops::RangeInclusive;

#[derive(Default, Debug, PartialEq)]
pub struct ContiguousRangeSet {
    intervals: Vec<RangeInclusive<usize>>,
}

impl ContiguousRangeSet {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, index: usize) {
        // First insertion
        if self.intervals.is_empty() {
            self.intervals.push(index..=index);
            return;
        }

        let lower_bound = self
            .intervals
            .partition_point(|interval| *interval.start() <= index);

        // Over maximum
        if lower_bound >= self.intervals.len() {
            let last_interval = self.intervals.last_mut().unwrap();

            if index <= *last_interval.end() {
                return;
            }

            if index == last_interval.end() + 1 {
                *last_interval = *last_interval.start()..=index;
            } else {
                self.intervals.push(index..=index);
            }

            return;
        }

        let matched_interval = self.intervals[lower_bound].clone();
        let previous_interval_opt = if lower_bound != 0 {
            Some(self.intervals[lower_bound - 1].clone())
        } else {
            None
        };

        if *matched_interval.start() > 0 && index == matched_interval.start() - 1 {
            self.intervals[lower_bound] = index..=*matched_interval.end();

            if let Some(previous_interval) = previous_interval_opt {
                if index == previous_interval.end() + 1 {
                    self.intervals[lower_bound] =
                        *previous_interval.start()..=*matched_interval.end();
                    self.intervals.remove(lower_bound - 1);
                }
            }

            return;
        }

        if matches!(&previous_interval_opt, Some(previous_interval) if index == previous_interval.end() + 1)
        {
            self.intervals[lower_bound - 1] = *previous_interval_opt.unwrap().start()..=index;

            return;
        }

        if index < *matched_interval.start() {
            self.intervals.insert(lower_bound, index..=index);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basics() {
        let mut set = ContiguousRangeSet::new();

        set.insert(3);

        assert_eq!(set.intervals, vec![3..=3]);

        set.insert(7);

        assert_eq!(set.intervals, vec![3..=3, 7..=7]);

        set.insert(1);

        assert_eq!(set.intervals, vec![1..=1, 3..=3, 7..=7]);

        set.insert(2);

        assert_eq!(set.intervals, vec![1..=3, 7..=7]);

        set.insert(4);

        assert_eq!(set.intervals, vec![1..=4, 7..=7]);

        set.insert(6);

        assert_eq!(set.intervals, vec![1..=4, 6..=7]);

        set.insert(5);

        assert_eq!(set.intervals, vec![1..=7]);

        set.insert(3);

        assert_eq!(set.intervals, vec![1..=7]);
    }
}
