fn main() {
    let score = 42;
    let grade = match score {
        50.. => "Pass",
        42 => "I'll make an exception",
        _ => "Fail"
    };
    println!("{}", grade);
}
