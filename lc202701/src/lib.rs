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