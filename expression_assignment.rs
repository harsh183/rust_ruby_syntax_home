fn main() {
    let score = 43;
    let grade = if score == 50 {
        "Pass"
    } else {
        "Fail"
    };

    println!("{}", grade);
}
