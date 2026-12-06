use semio_framework_repo_events::{Input, Interrupt, Payload, Progress, Store, StoreError};
use std::cell::Cell;
use std::env;
use std::io;

struct Control { stop_at: String, stop: Cell<bool> }
impl Interrupt for Control {
    fn cancelled(&self) -> bool { self.stop.get() }
    fn report(&self, progress: Progress) {
        if progress.step != self.stop_at { return }
        println!("phase {}", progress.step);
        let mut line = String::new();
        io::stdin().read_line(&mut line).unwrap();
        self.stop.set(line.trim_end() != "continue");
    }
}
fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    let control = Control { stop_at: args[4].clone(), stop: Cell::new(false) };
    let store = Store::new(&args[1]);
    let result = match args[0].as_str() {
        "replay" => store.replay(&control),
        "noop" => store.append(&[], &control),
        "append" => store.append(&[Input {
            id: args[2].clone(), kind: "fixture".into(),
            data: Payload::of(&"x".repeat(args[3].parse().unwrap())).unwrap(),
        }], &control),
        _ => panic!("unknown operation"),
    };
    match result {
        Ok(events) => println!("ok {}", events.into_iter().map(|event| event.id).collect::<Vec<_>>().join(",")),
        Err(StoreError::Cancelled) => { println!("cancelled"); std::process::exit(130) }
        Err(error) => { println!("error {error}"); std::process::exit(1) }
    }
}
