include!(env!("EN1997_REVIEW_SOURCE"));

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    println!("{:?}", precaution_review(args[0].parse().unwrap(), args[1].parse().unwrap(), &args[2], &args[3], &args[4]));
}
