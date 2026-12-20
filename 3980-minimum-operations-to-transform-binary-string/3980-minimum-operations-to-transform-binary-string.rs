impl Solution {
    pub fn min_operations(s1: String, s2: String) -> i32 {
        let mut b1 = s1.into_bytes();
        let b2 = s2.as_bytes();
        let mut ops = 0;

        for i in 0..s2.len() {
            // Already equal
            if b1[i] == b2[i] {
                continue;
            }
            // 0 -> 1
            else if b1[i] == b'0' {
                ops += 1;
            }
            // 1 -> 0
            else {
                // This is last element
                if i + 1 == s2.len() {
                    // Only one elem means impossible
                    if i == 0 {
                        return -1;
                    }
                    ops += 1;
                } else {
                    if b1[i + 1] == b'0' {
                        ops += 1;
                    }
                    b1[i + 1] = b'0';
                }
                ops += 1;
            }
        }
        ops
    }
}