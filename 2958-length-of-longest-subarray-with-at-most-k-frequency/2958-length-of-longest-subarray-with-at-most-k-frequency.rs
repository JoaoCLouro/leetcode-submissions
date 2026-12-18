use std::collections::HashMap;

impl Solution {
    pub fn max_subarray_length(nums: Vec<i32>, k: i32) -> i32 {
        let mut freq: HashMap<i32, i32> = HashMap::with_capacity(nums.len());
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
