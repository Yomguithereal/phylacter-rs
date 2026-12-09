pub mod cmp;
mod contiguous_range_set;
mod key;
// mod levenshtein;
mod mru;
mod multi_map;
mod queue_set;
mod sparse;
mod topk_heap;
mod union_find;

pub use contiguous_range_set::ContiguousRangeSet;
pub use key::ByteKey;
// pub use levenshtein::DamLevLte1Map;
pub use mru::MRUIndexMap;
pub use multi_map::LinkedMultiHashMap;
pub use queue_set::QueueSet;
pub use sparse::{SparseMap, SparseQueueSet};
pub use topk_heap::{TopKHeap, TopKHeapMap, TopKHeapMapWithTies};
pub use union_find::{UnionFind, UnionFindEntry};

pub mod mru_map {
    pub use super::mru::{Entry, OccupiedEntry, VacantEntry};
}
