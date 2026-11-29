/// A comparable and hashable composite byte key that only
/// allocates a single contiguous slice.
///
/// This can be thought of as an optimized [`Vec<Vec<u8>>`]
/// hashmap key.
///
/// It is only safe for fields whose size does not overflow a [`u32`].
#[derive(Clone, PartialEq, Eq, Hash, Default, Debug, PartialOrd, Ord)]
pub struct ByteKey {
    data: Vec<u8>,
}

impl ByteKey {
    pub fn new() -> Self {
        Self::default()
    }

    #[inline]
    pub fn push_field<T: AsRef<[u8]>>(&mut self, field: T) {
        // We are using length-prefix encoding
        let bytes = field.as_ref();
        self.data
            .extend_from_slice(&(bytes.len() as u32).to_le_bytes());
        self.data.extend_from_slice(bytes);
    }
}

impl<T: AsRef<[u8]>> Extend<T> for ByteKey {
    #[inline]
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        let iter = iter.into_iter();
        let size_hint = iter.size_hint();

        let fields = size_hint.1.unwrap_or(size_hint.0);

        // We reserve at least the number of bytes required for the length
        // prefix and 8 bytes for field data itself.
        self.data.reserve(fields * 4 + fields * 8);

        for x in iter {
            self.push_field(x.as_ref());
        }
    }
}

impl<T: AsRef<[u8]>> FromIterator<T> for ByteKey {
    #[inline]
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut key = Self::new();
        key.extend(iter);
        key
    }
}

#[cfg(feature = "serde")]
mod serde {
    use serde_core::{Deserialize, Serialize, Serializer};

    use super::*;

    impl Serialize for ByteKey {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: Serializer,
        {
            self.data.serialize(serializer)
        }
    }

    impl<'de> Deserialize<'de> for ByteKey {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: serde_core::Deserializer<'de>,
        {
            let data = <Vec<u8>>::deserialize(deserializer)?;

            Ok(Self { data })
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn test_disjoint_hashing() {
        let key1: ByteKey = ["one", "two"].into_iter().collect();
        let key2: ByteKey = [&b"on"[..], b"etwo"].into_iter().collect();

        assert_eq!(key1, key1);
        assert_ne!(key1, key2);

        let mut map: HashSet<ByteKey> = HashSet::new();
        map.insert(key1.clone());

        assert!(map.contains(&key1));
        assert!(!map.contains(&key2));
    }
}
