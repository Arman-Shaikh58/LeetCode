use std::io;

struct Solution;

impl Solution {
    pub fn traffic_signal(timer: i32) -> String {
        if timer == 0 {
            return "Green".to_string();
        } else if timer == 30 {
            return "Orange".to_string();
        } else if timer > 30 && timer <= 90 {
            return "Red".to_string();
        }
        "Invalid".to_string()
    }
}

fn main() {
    println!("Enter a number");
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let timer: i32 = input.trim().parse().unwrap();
    println!("Output: {}", Solution::traffic_signal(timer));
}
