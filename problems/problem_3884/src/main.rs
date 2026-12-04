struct Solution;

impl Solution {
    pub fn first_matching_index(s: String) -> i32 {
        let s = s.as_bytes();
        let len = s.len();
        for i in 0..(len + 1) >> 1 {
            if s[i] == s[len - i - 1] {
                return i as i32;
            }
        }
        -1
    }
}

fn main() {
    let s = String::from("abc");
    println!("Output: {}", Solution::first_matching_index(s));
}
