use std::io;

struct Solution;

impl Solution {
    pub fn resulting_string(s: String) -> String {
        let mut resulting_string = String::new();

        for ch in s.chars() {
            if resulting_string.is_empty() {
                resulting_string.push(ch);
            } else {
                let last_char = resulting_string.pop().unwrap();
                if ((last_char as u8) as i32 - (ch as u8) as i32).abs() == 1
                    || ((last_char as u8) as i32 - (ch as u8) as i32).abs() == 25
                {
                    continue;
                } else {
                    resulting_string.push(last_char);
                    resulting_string.push(ch);
                }
            }
        }
        resulting_string
    }
}

fn main() {
    println!("Enter the String");
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string();
    println!("Output: {}", Solution::resulting_string(s));
}
