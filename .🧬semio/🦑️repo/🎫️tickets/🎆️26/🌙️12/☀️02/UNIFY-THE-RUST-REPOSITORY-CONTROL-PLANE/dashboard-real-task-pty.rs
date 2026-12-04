#[path = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧭️journeys/🖥️terminal/🦀️.rs"]
mod terminal;
use std::{path::Path, time::Duration};
fn main() {
 let args: Vec<String> = std::env::args().collect();
 let locale=&args[3];
 let mut term=terminal::Terminal::spawn(Path::new(&args[1]), &["--language",locale],Path::new(&args[2]),&[],32,110);
 let short=Duration::from_secs(20); let long=Duration::from_secs(110);
 term.wait_for(if locale=="en" {"New task"} else {"Neue Aufgabe"},short).unwrap();
 term.leader("n");
 term.wait_for(if locale=="en" {"commands"} else {"Befehle"},short).unwrap();
 term.type_text("captured-run");
 term.wait_for(if locale=="en" {"1 of"} else {"1 von"},short).unwrap();
 term.send(terminal::ENTER);
 let start=if locale=="en" {"[ Start ]"} else {"[ Starten ]"};
 let screen=term.wait_until("task form or output",short,|s|s.contains(start)||s.contains("body stdout")).unwrap();
 if !screen.contains("body stdout") {term.send(terminal::ENTER);}
 term.wait_until("task output or successful exit",long,|s|s.contains("body stdout app:probe")||s.contains("Code 0")).unwrap();
 assert!(term.transcript().contains("body stdout app:probe"),"expected real task output in terminal transcript");
 term.leader("h");
 term.wait_until("captured task exited",long,|s|s.lines().any(|line|line.contains("captured-run") && line.contains(if locale=="en" {"exited"} else {"beendet"}))).unwrap();
 term.checkpoint(&format!("real-task-{locale}"));
 println!("screen-reached: {locale} app:probe");
}
