impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut prev = HashMap::new();

        for (i, &n) in nums.iter().enumerate() {
            let x = target - n;
            if let Some(&index) = prev.get(&x) {
                return vec![index as i32, i as i32];
            }
            prev.insert(nums[i], i);
        }
        vec![]

    }
}
