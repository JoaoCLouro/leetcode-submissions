use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

#[derive(Default)]
struct FxHasher(u64);

impl Hasher for FxHasher {
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = (self.0.rotate_left(5) ^ b as u64).wrapping_mul(0x517cc1b727220a95);
        }
    }

    #[inline]
    fn write_i32(&mut self, i: i32) {
        self.0 = (self.0.rotate_left(5) ^ i as u64).wrapping_mul(0x517cc1b727220a95);
    }

    #[inline]
    fn finish(&self) -> u64 {
        self.0
    }
}

type FastMap<K, V> = HashMap<K, V, BuildHasherDefault<FxHasher>>;

impl Solution {
    pub fn max_subarray_length(nums: Vec<i32>, k: i32) -> i32 {
        let mut freq: FastMap<i32, i32> = FastMap::with_capacity_and_hasher(nums.len(), Default::default());
        let mut start = 0;
        let mut over_k = 0;

        for &x in &nums {
            let count = freq.entry(x).or_insert(0);
            *count += 1;
            if *count == k + 1 {
                over_k += 1;
            }

            if over_k > 0 {
                let left_count = freq.get_mut(&nums[start]).unwrap();
                if *left_count == k + 1 {
                    over_k -= 1;
                }
                *left_count -= 1;
                start += 1;
            }
        }

        (nums.len() - start) as i32
    }
}
