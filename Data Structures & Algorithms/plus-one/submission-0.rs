impl Solution {
    pub fn plus_one(mut digits: Vec<i32>) -> Vec<i32> {
        let mut res = digits;

        for i in (0..res.len()).rev() {
            if res[i] < 9 {
                res[i] += 1;
                return res;
            }
            res[i] = 0;
        }
        res.insert(0, 1);
        res
    }
}
