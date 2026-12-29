impl Solution {
    pub fn majority_element(nums: Vec<i32>) -> i32 {
        let mut map = HashMap::new();
        let mut max = 0;
        let mut res = 0;

        for i in 0..nums.len() {
            let count = map.entry(nums[i]).or_insert(0);
            *count += 1;
            if *count > max {
                max = *count;
                res = nums[i];
            }
        }

        res
    }
}
