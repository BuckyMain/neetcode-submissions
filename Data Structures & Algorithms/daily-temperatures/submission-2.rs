impl Solution {
    pub fn daily_temperatures(temperatures: Vec<i32>) -> Vec<i32> {
        let length = temperatures.len();
        let mut res = vec![0i32; length];

        for i in (0..length.saturating_sub(1)).rev() {
            let mut j = i + 1;
            while j < length && temperatures[j] <= temperatures[i] {
                if res [j] == 0 {
                    j = length;
                    break;
                }
                j += res[j] as usize;
            }
            if j < length {
                res[i] = (j - i) as i32;
            }
        }
    res
    }
}
