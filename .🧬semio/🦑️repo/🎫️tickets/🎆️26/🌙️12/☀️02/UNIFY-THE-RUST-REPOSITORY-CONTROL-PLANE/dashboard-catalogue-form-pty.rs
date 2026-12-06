#[path = "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧭️journeys/🖥️terminal/🦀️.rs"]
mod terminal;
use std::{path::Path, time::Duration};
fn main(){
 let args:Vec<_>=std::env::args().collect(); let root=Path::new(&args[2]);
 let mut term=terminal::Terminal::spawn(Path::new(&args[1]), &["--language","en"],root,&[],32,110);
 let limit=Duration::from_secs(30);
 term.wait_for("New task",limit).unwrap();
 term.wait_for("discovering",limit).unwrap();
 term.leader("n");term.wait_for("commands",limit).unwrap();term.type_text("configured");
 term.wait_for("1 of",limit).unwrap();term.send(terminal::ENTER);
 term.wait_for("required",limit).unwrap();term.type_text("retained-payload-123");
 let before=term.wait_for("retained-payload-123",limit).unwrap();assert!(before.contains("discovering"),"the form was typed after discovery: {before}");term.checkpoint("catalogue-form-before");
 let after=term.wait_until("discovery completes while form remains",limit,|s|s.contains("retained-payload-123")&&!s.contains("discovering")).unwrap();
 assert!(after.contains("Message")&&after.contains("retained-payload-123"));
 term.checkpoint("catalogue-form-after");println!("form survived discovery");
}
