use std::io::{self, Read};
const MAX_CELLS: usize = 16_384;
#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📋️clipboard/tab-separated.rs"]
mod grammar;
use grammar::{TabSeparatedAction::{FieldEnd, Ready, RowEnd, Text}, TabSeparatedActions};

fn streamed(text: &str, grant: usize) -> Result<Vec<Vec<String>>, &'static str> {
    let mut actions = TabSeparatedActions::new(text);
    assert_eq!(actions.next(text, 0), Ok(None));
    let substitute = text.to_owned();
    if !text.is_empty() {
        assert_eq!(actions.next(&substitute, grant), Err("clipboard text source changed"));
        assert_eq!(actions.position(), 0);
    }
    let (mut output, mut row, mut field) = (Vec::new(), Vec::new(), String::new());
    loop {
        let before = actions.position();
        let event = actions.next(text, grant);
        assert!(actions.position() - before <= 4 * grant);
        match event? {
            Some(Ready) => return Ok(output),
            Some(Text(value)) => field.push(value),
            Some(FieldEnd) => row.push(std::mem::take(&mut field)),
            Some(RowEnd) => output.push(std::mem::take(&mut row)),
            None => assert!(actions.position() > before),
        }
    }
}

fn main() {
    let mut text = String::new();
    io::stdin().read_to_string(&mut text).unwrap();
    let result = grammar::collect(&text);
    for grant in [1, 2, 7] {
        assert_eq!(streamed(&text, grant), result);
    }
    match result {
        Err(error) => println!("!{error}"),
        Ok(rows) => for row in rows {
            for (index, field) in row.iter().enumerate() {
                if index > 0 { print!("\t"); }
                for byte in field.bytes() { print!("{byte:02x}"); }
            }
            println!();
        },
    }
}
