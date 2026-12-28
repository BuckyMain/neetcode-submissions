impl Solution {
    pub fn is_happy(n: i32) -> bool {
        
        let mut slow = n;
        let mut fast = Self::sum_of_squares(n);
        let mut power = 1;
        let mut lam = 1;
        while slow != fast {
            if power == lam {
                slow = fast;
                power *= 2;
                lam = 0;
            }
            fast = Self::sum_of_squares(fast);
            lam += 1;
        }
        fast == 1
    }

    fn sum_of_squares(mut n: i32) -> i32 {
        let mut output = 0;
        while n > 0 {
            let digit = n % 10;
            output += digit * digit;
            n /= 10;
        }
        output
    }
}
