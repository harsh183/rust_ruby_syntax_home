fn main() {
    let nums = vec![1, 2, 3];
    let odd: Vec<i64> = nums.into_iter().filter(|item| item % 2 == 1).collect();
    println!("{:?}", odd);
}
