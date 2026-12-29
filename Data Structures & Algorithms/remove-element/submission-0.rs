impl Solution {
    pub fn remove_element(nums: &mut Vec<i32>, val: i32) -> i32 {

        let mut counter = 0;
        let mut length = nums.len();
        while counter < length {
            if nums[counter] == val {
                length -= 1;
                nums[counter] = nums[length];
            } else {
                counter += 1;
            }
        }
        counter as i32
    }
}
