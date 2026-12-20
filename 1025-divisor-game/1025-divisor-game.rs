use std::cmp;

impl Solution {
    pub fn divisor_game(n: i32) -> bool {
        // If n is even alice can pick 1 forcing Bob to pick an odd number
        // If Bob pick an odd number gives a even number back to Alice to choose 
        n % 2 == 0
    }
}