pub struct Solution {
    bad: i32,
}

impl Solution {
    #[allow(non_snake_case)]
    fn isBadVersion(&self, version: i32) -> bool {
        version >= self.bad
    }

    pub fn first_bad_version(&self, n: i32) -> i32 {
        // 278
        let (mut first, mut last) = (1, n);
        while first < last {
            let mid = first + (last - first) / 2;
            if self.isBadVersion(mid) {
                last = mid;
            } else {
                first = mid + 1;
            }
        }
        first
    }
}

pub fn second_highest(s: String) -> i32 {
    // 1796
    let (mut large1, mut large2) = (-1i32, -1i32);
    for digit in s.bytes() {
        if digit.is_ascii_digit() {
            let digit = (digit - b'0') as i32;
            if digit > large1 {
                large2 = large1;
                large1 = digit;
            } else if digit < large1 && digit > large2 {
                large2 = digit;
            }
        }
    }
    large2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_first_bad_version() {
        let sol = Solution { bad: 4 };
        assert_eq!(sol.first_bad_version(5), 4);

        let sol_single = Solution { bad: 1 };
        assert_eq!(sol_single.first_bad_version(1), 1);
    }
}