use std::collections::HashMap;

impl Solution {
    pub fn max_subarray_length(nums: Vec<i32>, k: i32) -> i32 {
        let mut freq: HashMap<i32, i32> = HashMap::new();
        let mut start = 0;
        let mut max_len = 0;

        for (end, &x) in nums.iter().enumerate() {
            *freq.entry(x).or_insert(0) += 1;

            while freq[&x] > k {
                let left_val = nums[start];
                *freq.get_mut(&left_val).unwrap() -= 1;
                start += 1;
            }

            max_len = max_len.max(end - start + 1);
        }

        max_len as i32
    }
}
