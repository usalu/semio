use semio_framework_process_identity::observe;

fn main() {
    for pid in std::env::args().skip(1).map(|arg| arg.parse::<u64>().unwrap()) {
        match observe(pid) {
            Some(owner) => println!("{} {} {} {}",owner.pid,owner.start_ms,owner.boot_at_ms,owner.now_ms),
            None => println!("{pid} unknown"),
        }
    }
}
