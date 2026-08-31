class Solution {
    public int maxProfit(int[] prices) {
        
        int maxProfit = 0;

        for (int i = 0; i < prices.length; i++) {
            for (int j = 0; j < prices.length; j++) {
                int profit = prices[j] - prices[i];
                if (i < j && profit > maxProfit) {
                    maxProfit = profit;
                }
            }
        }
        return maxProfit;
    }
}
