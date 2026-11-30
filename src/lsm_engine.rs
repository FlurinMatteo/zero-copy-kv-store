use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};

pub struct SimdBloomFilter {
    bitset: Vec<u64>,
    num_hashes: u32,
}

impl SimdBloomFilter {
    pub fn with_capacity(num_bits: usize, num_hashes: u32) -> Self {
        let words = num_bits.div_ceil(64);
        Self {
            bitset: vec![0u64; words],
            num_hashes,
        }
    }

    pub fn insert(&mut self, key: &[u8]) {
        let (h1, h2) = Self::hash_pair(key);
        let bit_len = (self.bitset.len() * 64) as u64;
        for i in 0..self.num_hashes {
            let bit = (h1.wrapping_add((i as u64).wrapping_mul(h2))) % bit_len;
            self.bitset[(bit / 64) as usize] |= 1u64 << (bit % 64);
        }
    }

    pub fn may_contain(&self, key: &[u8]) -> bool {
        let (h1, h2) = Self::hash_pair(key);
        let bit_len = (self.bitset.len() * 64) as u64;
        for i in 0..self.num_hashes {
            let bit = (h1.wrapping_add((i as u64).wrapping_mul(h2))) % bit_len;
            if (self.bitset[(bit / 64) as usize] & (1u64 << (bit % 64))) == 0 {
                return false;
            }
        }
        true
    }

    fn hash_pair(data: &[u8]) -> (u64, u64) {
        let mut h1: u64 = 0xcbf29ce484222325;
        let mut h2: u64 = 0x100000001b3;
        for &b in data {
            h1 ^= b as u64;
            h1 = h1.wrapping_mul(0x100000001b3);
            h2 = h2.rotate_left(7) ^ (b as u64);
        }
        (h1, h2 | 1)
    }
}

pub struct MemTable {
    entries: BTreeMap<Vec<u8>, Option<Vec<u8>>>,
    bloom: SimdBloomFilter,
    seq: AtomicU64,
    bytes_used: usize,
}

impl MemTable {
    pub fn new() -> Self {
        Self {
            entries: BTreeMap::new(),
            bloom: SimdBloomFilter::with_capacity(65_536, 7),
            seq: AtomicU64::new(1),
            bytes_used: 0,
        }
    }

    pub fn put(&mut self, key: Vec<u8>, value: Vec<u8>) -> u64 {
        self.bytes_used += key.len() + value.len();
        self.bloom.insert(&key);
        self.entries.insert(key, Some(value));
        self.seq.fetch_add(1, Ordering::SeqCst)
    }

    pub fn get(&self, key: &[u8]) -> Option<&[u8]> {
        if !self.bloom.may_contain(key) {
            return None;
        }
        self.entries.get(key).and_then(|v| v.as_deref())
    }
}
