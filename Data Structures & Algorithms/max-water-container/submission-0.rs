use std::cmp;

impl Solution {
    pub fn max_area(heights: Vec<i32>) -> i32 {
        let mut res = 0;

        let mut l = 0;
        let mut r = heights.len() - 1;

        while l < r {
            let area = (r - l) as i32 * cmp::min(heights[l], heights[r]);
            if area > res {
                res = area;
            }
            if heights[l] > heights[r] {
                r -= 1;
                continue;
            } else if heights[l] < heights[r] {
                l += 1;
                continue;
            }
            l += 1;
            r -= 1;
        }
    res


    }
}
