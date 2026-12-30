//! 🎯 Exercises the live table-cell wire owner without compiling the UI workspace.
#[path = "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🧬️contract/📊️table-cell-pick/🦀️.rs"]
mod owner;
use std::io::{self, BufRead};

fn main() {
    for line in io::stdin().lock().lines() {
        let line = line.unwrap(); let fields: Vec<_> = line.split('\t').collect();
        match fields[0] {
            "v" => {
                let pick = owner::TableCellPick { row: fields[1].parse().unwrap(), column: fields[2].parse().unwrap(), window: fields[3], table: fields[4], scope: fields[5] };
                let id = pick.id(); assert_eq!(owner::TableCellPick::parse(&id), Some(pick)); println!("{id}");
            }
            "i" => println!("{}", owner::TableCellPick::parse(fields[1]).is_none()),
            _ => panic!("unknown case"),
        }
    }
}
