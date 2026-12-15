impl Solution {
pub fn encode(strs: Vec<String>) -> String {
    let mut encoded_string = String::new();
    for s in &strs {
        encoded_string.push_str(&s.len().to_string());
        encoded_string.push('#');
        encoded_string.push_str(s);
    }
    encoded_string
}

pub fn decode(s: String) -> Vec<String> {
    let mut decoded_string = vec![];
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let mut j = i;
        while bytes[j] != b'#' {
            j += 1;
        }
        let length: usize = s[i..j].parse().unwrap();
        i = j + 1;
        j = i + length;
        decoded_string.push(s[i..j].to_string());
        i = j;
    }
    decoded_string
}
}
