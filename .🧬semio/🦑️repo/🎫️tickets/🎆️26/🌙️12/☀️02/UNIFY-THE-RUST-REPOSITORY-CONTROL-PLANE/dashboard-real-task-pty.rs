#[path = "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧭️journeys/🖥️terminal/🦀️.rs"]
mod terminal;
use std::{path::Path, time::Duration};
fn main() {
 let args: Vec<String> = std::env::args().collect();
 let locale=&args[3];
 let marker=std::env::var("SEMIO_PROOF_TASK_OUTPUT").unwrap_or_else(|_|"body stdout app:probe".into());
 let mut term=terminal::Terminal::spawn(Path::new(&args[1]), &["--language",locale],Path::new(&args[2]),&[],32,110);
 let short=Duration::from_secs(20);
 let timeout=std::env::var("SEMIO_PROOF_TASK_WAIT_SECONDS").ok().and_then(|v|v.parse::<u64>().ok()).unwrap_or(110);
 let long=Duration::from_secs(timeout);
 term.wait_for(if locale=="en" {"New task"} else {"Neue Aufgabe"},short).unwrap();
 term.leader("n");
 term.wait_for(if locale=="en" {"commands"} else {"Befehle"},short).unwrap();
 term.type_text("captured-run");
 term.wait_for(if locale=="en" {"1 of"} else {"1 von"},short).unwrap();
 term.send(terminal::ENTER);
 let start=if locale=="en" {"[ Start ]"} else {"[ Starten ]"};
 let screen=term.wait_until("task form or output",short,|s|s.contains(start)||s.contains("body stdout")).unwrap();
 if !screen.contains("body stdout") {term.send(terminal::ENTER);}
 if std::env::var_os("SEMIO_PROOF_CANCEL_QUEUED").is_some() {
  let marker=std::env::var("SEMIO_PROOF_QUEUE_OUTPUT").ok();
  term.wait_until("capacity queue",long,|s|s.contains("[capacity] waiting") || s.contains("[capacity] warte")
    || marker.as_ref().is_some_and(|text|s.contains(text))).unwrap();
  term.checkpoint(&format!("queued-before-stop-{locale}"));
  term.leader("h");
  term.wait_until("running task row",short,|s|s.lines().any(|l|l.contains("captured-run") && l.contains(if locale=="en"{"running"}else{"läuft"}))).unwrap();
  term.send(b"\x1b[F");
  term.wait_for(if locale=="en"{"Ctrl+B c stop"}else{"Ctrl+B c anhalten"},short).unwrap();
  term.leader("c");
  term.wait_until("cancelled task exited",short,|s|s.lines().any(|l|l.contains("captured-run") && l.contains(if locale=="en"{"exited"}else{"beendet"}))).unwrap();
  term.checkpoint(&format!("queued-after-stop-{locale}"));
  println!("queued task stopped: {locale}");
  return;
 }
 std::thread::sleep(Duration::from_secs(2));
 term.checkpoint(&format!("tracked-submitted-{locale}"));
 let exit_word=if locale=="en"{"exit "}else{"Code "};
 let output=term.wait_until("task output or exit",long,|s|s.contains(&marker)||s.lines().any(|line|line.split(exit_word).skip(1).any(|tail|tail.as_bytes().first().is_some_and(u8::is_ascii_digit)))).unwrap();
 term.checkpoint(&format!("tracked-output-{locale}"));
 assert!(output.contains(&marker)||term.transcript().contains(&marker),"expected real task output on the terminal");
 term.leader("h");
 term.wait_until("captured task exited",long,|s|s.lines().any(|line|line.contains("captured-run") && line.contains(if locale=="en" {"exited"} else {"beendet"}))).unwrap();
 term.checkpoint(&format!("real-task-{locale}"));
 println!("screen-reached: {locale} {marker}");
}
