#[cfg(not(test))]
fn main() {
    let mut args = std::env::args_os().skip(1);
    let path = std::path::PathBuf::from(args.next().unwrap());
    let now = args.next().unwrap().into_string().unwrap().parse().unwrap();
    let live_pid: u64 = args.next().unwrap().into_string().unwrap().parse().unwrap();
    let record = journal::read(&path, now, |pid| pid == live_pid).unwrap();
    println!("{}", serde_json::to_string(&record).unwrap());
}
