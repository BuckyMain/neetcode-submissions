impl Solution {
    pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
        let set: HashSet<i32> = nums.into_iter().collect();
        let mut res = 0;

        for &num in &set {
            if !set.contains(&(num - 1)) {
                let mut curr_num = num;
                let mut curr_streak = 1;

                while set.contains(&(curr_num + 1)) {
                    curr_num += 1;
                    curr_streak += 1;
                }
                res = std::cmp::max(res, curr_streak);
            }
        }
        res
    }
}
