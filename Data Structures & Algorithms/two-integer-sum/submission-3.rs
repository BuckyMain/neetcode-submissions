impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut prv = HashMap::new();

        for (i, &num) in nums.iter().enumerate() {
            let x = target - num;
            if let Some(&index) = prv.get(&x) {
                return vec![index as i32, i as i32];
            }
            prv.insert(nums[i], i);
        }
        vec![]
    }
}
