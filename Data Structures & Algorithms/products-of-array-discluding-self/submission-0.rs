impl Solution {
    pub fn product_except_self(nums: Vec<i32>) -> Vec<i32> {
        let mut res = vec![1; nums.len()];
        let mut prefix = 1;
        for i in 0..nums.len() {
            res[i] = prefix;
            prefix *= nums[i];
        }
        let mut post = 1;
        for i in (0..nums.len()).rev() {
            res[i] *= post;
            post *= nums[i];
        }
        res
    }
}
