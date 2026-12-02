pub mod cmp;
mod key;
mod levenshtein;
mod mru;
mod multi_map;
mod sparse;
mod topk_heap;
mod union_find;

pub use key::ByteKey;
pub use levenshtein::DamLevLte1Map;
pub use mru::MRUIndexMap;
pub use multi_map::LinkedMultiHashMap;
pub use sparse::SparseMap;
pub use topk_heap::{TopKHeap, TopKHeapMap, TopKHeapMapWithTies};
pub use union_find::{UnionFind, UnionFindEntry};

pub mod mru_map {
    pub use super::mru::{Entry, OccupiedEntry, VacantEntry};
}
