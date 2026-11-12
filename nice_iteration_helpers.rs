fn main() {
    let nums = vec![1, 2, 3];
    let odd_sq_product = nums.into_iter()
        .filter(|item| item % 2 == 1)
        .map(|item| item*item)
        .fold(1, |acc, item| acc * item);
    println!("{}", odd_sq_product);
}
