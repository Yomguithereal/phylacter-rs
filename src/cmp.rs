use std::cmp::Ordering;

/// A generic wrapper implementing an "arbitrary" order where all values are
/// equal. This is sometimes useful to let heaps etc. store a payload that should
/// not have an impact on the ordering.
#[derive(Clone, Debug)]
#[repr(transparent)]
pub struct Arbitrary<T>(pub T);

impl<T> PartialEq for Arbitrary<T> {
    #[inline(always)]
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

impl<T> Eq for Arbitrary<T> {}

impl<T> PartialOrd for Arbitrary<T> {
    #[inline(always)]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T> Ord for Arbitrary<T> {
    #[inline(always)]
    fn cmp(&self, _other: &Self) -> Ordering {
        Ordering::Equal
    }
}

/// A generic wrapper that can reverse, or nor, the order implementation of the
/// given value.
#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(transparent)]
pub struct MaybeReverse<T: PartialEq + Eq + PartialOrd + Ord, const R: bool>(pub T);

impl<T: PartialEq + Eq + PartialOrd + Ord, const R: bool> PartialOrd for MaybeReverse<T, R> {
    #[inline(always)]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T: PartialEq + Eq + PartialOrd + Ord, const R: bool> Ord for MaybeReverse<T, R> {
    #[inline(always)]
    fn cmp(&self, other: &Self) -> Ordering {
        if R {
            self.0.cmp(&other.0).reverse()
        } else {
            self.0.cmp(&other.0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_arbitrary() {
        assert_eq!(Arbitrary("one"), Arbitrary("two"));
    }

    #[test]
    fn test_maybe_reversed() {
        assert_eq!(
            MaybeReverse::<_, false>(1).cmp(&MaybeReverse::<_, false>(2)),
            Ordering::Less
        );
        assert_eq!(
            MaybeReverse::<_, true>(1).cmp(&MaybeReverse::<_, true>(2)),
            Ordering::Greater
        );
    }
}
