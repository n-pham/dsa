pub fn first_matching_index(s: String) -> i32 {
    // 3884
    let bytes = s.as_bytes();
    let n = bytes.len();
    for i in 0..n {
        if bytes[i] == bytes[n - i - 1] {
            return i as i32;
        }
    }
    -1
}

pub fn is_prefix_string(s: String, words: Vec<String>) -> bool {
    // 1961
    let mut prefix_string = String::from("");
    for word in words {
        prefix_string += &word;
        if prefix_string == s {
            return true;
        }
    }
    false
}
