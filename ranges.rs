fn main() {
    let exclusive_range = 1..3;
    assert_eq!(1+2, exclusive_range.sum());

    let inclusive_range = 1..=3;
    assert_eq!(1+2+3, inclusive_range.sum());

    let unbounded_range_end = 100..;
    let unbounded_range_start = ..99;
    println!("{:?} {:?}", unbounded_range_end, unbounded_range_start);

    let age = 26;
    match age {
        0...26 => println!("still cool"),
        _ => println!("unc"),
    }
}
