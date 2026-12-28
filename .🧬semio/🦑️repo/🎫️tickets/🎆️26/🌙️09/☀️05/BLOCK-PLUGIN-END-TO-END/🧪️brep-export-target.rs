//! 🧪️ Runs Block’s pure BRep export-selection implementation against shared fixtures.
#[path = "../../../../../../../✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-brep-source/🧭️target/🦀️.rs"]
mod target;

use target::{Resolution, Scan, Source};

fn main() {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    let selection_count: usize = arguments[1].parse().unwrap();
    let (active, selection, rows) = (arguments[0].as_str(), &arguments[2..2 + selection_count], &arguments[2 + selection_count..]);
    let rows: Vec<_> = rows.chunks_exact(2).map(|row| (row[0].as_str(), row[1].as_str())).collect();
    let selection = target::target(selection, (active != "-").then_some(active));
    let mut scan = Scan::default();
    loop {
        let row = rows.get(scan.index).copied();
        let decision = scan.step(selection, row.map(|(id, _)| id), || match row.unwrap().1 {
            "available" => Source::Available,
            "damaged" => Source::Damaged,
            "absent" => Source::Absent,
            value => panic!("unknown source state {value}"),
        });
        let result = match decision {
            Resolution::Pending => continue,
            Resolution::Export(index) => match rows[index].1 {
                "available" => rows[index].0,
                "damaged" => "damaged",
                "absent" => "no-source",
                value => panic!("unknown source state {value}"),
            },
            Resolution::NoSource => "no-source",
            Resolution::MissingTarget => "missing-target",
            Resolution::Damaged => "damaged",
            Resolution::Choose => "choose",
        };
        println!("{result}");
        return;
    }
}
