use std::collections::HashMap;

struct Solution;

impl Solution {
    pub fn toggle_light_bulbs(bulbs: Vec<i32>) -> Vec<i32> {
        let mut light_map: HashMap<i32, bool> = HashMap::new();
        for (_, value) in bulbs.iter().enumerate() {
            if !light_map.contains_key(value) {
                light_map.insert(*value, true);
            } else {
                let value = light_map.get_mut(value).unwrap();
                *value = !*value;
            }
        }
        let mut result: Vec<i32> = Vec::new();
        for val in light_map.iter() {
            if *val.1 == true {
                result.push(*val.0);
            }
        }

        result.sort_unstable();
        result
    }
}

fn main() {
    let bulbs = vec![10, 30, 20, 10];
    println!("Output: {:?}", Solution::toggle_light_bulbs(bulbs));
}
