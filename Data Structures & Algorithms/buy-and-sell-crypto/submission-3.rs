impl Solution {
    pub fn max_profit(prices: Vec<i32>) -> i32 {
        let mut profit = 0;
        let mut buy = prices[0];

        for i in 1..prices.len() {
            let sell = prices[i];
            if sell - buy > profit {
                profit = sell - buy;
            } else if prices[i] < buy {
                buy = prices[i];
            }
        }
        profit
    
    }
}
