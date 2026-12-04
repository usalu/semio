#[path = "../../../../../../../🧰️framework/🔨️modules/🖼️canvas/🎬️scene/🚦️frame-gate/🦀️.rs"]
mod gate;
use std::io::{self, BufRead};
fn main() {
    let mut gate = gate::FrameGate::default();
    let mut cache = gate::RevisionCache::default();
    let mut builds = 0;
    for line in io::stdin().lock().lines() {
        let op = line.unwrap();
        if op == "change" { gate.invalidate(); }
        else {
            let mut attempted = false;
            let presented = gate.frame(false, |revision| -> Result<bool, ()> {
                attempted = true;
                cache.get_or_build(revision, || { builds += 1; revision });
                Ok(op == "present")
            }).unwrap();
            println!("{} {} {} {}", gate.revision(), attempted as u8, presented as u8, builds);
        }
    }
}
