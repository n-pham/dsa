use std::collections::HashMap;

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

pub fn min_deletion(s: String, k: i32) -> i32 {
    // 3545
    let mut counts = [0; 26];
    for b in s.bytes() {
        counts[(b - b'a') as usize] += 1;
    }

    let mut freqs: Vec<i32> = counts.into_iter().filter(|&c| c > 0).collect();

    let k = k as usize;
    if freqs.len() <= k {
        return 0;
    }
    freqs.sort_unstable();
    freqs.iter().take(freqs.len() - k).sum()
}

pub fn bulb_switch(n: i32) -> i32 {
    // 319
    (n as f64).sqrt() as i32
    // let n = n as usize;
    // let mut v = vec![1; n];
    // for k in 2..=n {
    //     for i in ((k-1)..n).step_by(k) {
    //         v[i] ^= 1;
    //     }
    // }
    // v.into_iter().sum()
}

pub fn toggle_light_bulbs(bulbs: Vec<i32>) -> Vec<i32> {
    // 3842
    let mut counts = [0usize; 101];
    for bulb in bulbs {
        counts[bulb as usize] += 1;
    }
    counts
        .into_iter()
        .enumerate()
        .filter(|&(_, count)| count%2 == 1)
        .map(|(num, _)| num as i32)
        .collect()
}

pub fn traffic_signal(timer: i32) -> String {
    // 3894
    match timer {
        0 => "Green",
        30 => "Orange",
        31..=90 => "Red",
        _ => "Invalid",
    }.to_string()
}

pub fn kth_distinct_uniques(arr: Vec<String>, k: i32) -> String {
    // 2053
    let mut counts = HashMap::new();
    let mut unique_pos = 0;
    for s in &arr {
        counts.entry(s).or_insert_with(|| {
            unique_pos += 1;
            1
        });
        if unique_pos == k {
            return s.clone();
        }
    }
    arr.into_iter().next().unwrap_or_default()
}

pub fn kth_distinct(arr: Vec<String>, k: i32) -> String {
    // 2053
    let mut counts = HashMap::with_capacity(arr.len());
    for s in &arr {
        *counts.entry(s.as_str()).or_insert(0) += 1;
    }
    let mut remaining = k;
    for s in &arr {
        if counts[s.as_str()] == 1 {
            remaining -= 1;
            if remaining == 0 {
                return s.clone();
            }
        }
    }
    String::new()
}

pub fn find_center(edges: Vec<Vec<i32>>) -> i32 {
    // 1791
    let (e1, e2) = (&edges[0], &edges[1]);
    if e1[0] == e2[0] || e1[0] == e2[1] {
        return e1[0];
    }
    e1[1]
}
