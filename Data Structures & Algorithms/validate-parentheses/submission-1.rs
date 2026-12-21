impl Solution {
    pub fn is_valid(s: String) -> bool {
        let mut stack = Vec::new();
        let map = HashMap::from([
            (')', '('),
            (']', '['),
            ('}', '{'),
        ]);

        for c in s.chars() {
            if let Some(&expected_open) = map.get(&c) {
                if stack.pop() != Some(expected_open) {
                    return false;
                }
            } else {
                stack.push(c);
            }
        }
        stack.is_empty()
    }
}
