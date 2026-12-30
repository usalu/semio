#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📚️worksheet-name/collector.rs"]
mod collector;
use collector::{NameLanguage, NameRead, NameReader, NameSelection, NameSourceBinding, WorksheetNameCollector};

struct Reader { names: Vec<String>, index: usize, held: bool, done: bool, generation: u64 }
impl NameReader for Reader {
    fn binding(&self) -> NameSourceBinding { NameSourceBinding { generation: self.generation, revision: [3; 32], root: 4, sheets: 5, dialect: 1 } }
    fn current(&self) -> Result<Option<(&str, usize)>, &'static str> { Ok(self.held.then(|| (self.names[self.index].as_str(), self.index))) }
    fn advance(&mut self, grant: usize) -> Result<(usize, NameRead), &'static str> {
        if self.held { return Ok((0, NameRead::Name)); }
        if self.done { return Ok((0, NameRead::Complete)); }
        if grant == 0 { return Ok((0, NameRead::Pending)); }
        if self.index == self.names.len() { self.done = true; return Ok((1, NameRead::Complete)); }
        self.held = true; Ok((1, NameRead::Name))
    }
    fn consume(&mut self) -> bool { if !self.held { return false; } self.held = false; self.index += 1; true }
    fn rewind(&mut self) { self.index = 0; self.held = false; self.done = false; }
}

fn select(names: Vec<String>, language: NameLanguage, grant: usize) -> String {
    let mut reader = Reader { names, index: 0, held: false, done: false, generation: 1 };
    let mut collector = WorksheetNameCollector::new(language);
    assert_eq!(collector.advance(&mut reader, 0).unwrap(), (0, NameSelection::Pending));
    for _ in 0..1_000_000 {
        let (used, status) = collector.advance(&mut reader, grant).unwrap();
        assert!(used <= grant);
        if let NameSelection::Complete(suffix) = status { return format!("{}{suffix}", language.stem()); }
    }
    panic!("name selection did not finish")
}

fn main() {
    for line in include_str!("/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📚️worksheet-name/names.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        let language = if fields[1] == "en" { NameLanguage::English } else { NameLanguage::German };
        let names = if fields[2] == "-" { vec![] } else { fields[2].split('|').map(str::to_owned).collect() };
        for grant in [1, 2, 17] { assert_eq!(select(names.clone(), language, grant), fields[3], "{}", fields[0]); }
    }
    let page = (1025..=2048).map(|number| format!("Sheet{number}")).collect();
    assert_eq!(select(page, NameLanguage::English, 1), "Sheet2049");
    assert_eq!(select(vec!["Sheet1".into(), format!("Sheet{}", "9".repeat(100_000))], NameLanguage::English, 1), "Sheet3");
    let mut random = 17u64;
    for case in 0..200 {
        let language = if case % 2 == 0 { NameLanguage::English } else { NameLanguage::German };
        let stem = language.stem();
        let mut names = Vec::new();
        for _ in 0..case % 37 {
            random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
            let prefix = match random % 4 { 0 => stem.to_ascii_uppercase(), 1 => stem.to_ascii_lowercase(), 2 => format!("{stem}0"), _ => "other".into() };
            names.push(format!("{prefix}{}", (random >> 8) % 70 + 1));
        }
        let mut suffix = names.len() + 1;
        while names.iter().any(|name| name.to_lowercase() == format!("{stem}{suffix}").to_lowercase()) { suffix += 1; }
        assert_eq!(select(names, language, 1), format!("{stem}{suffix}"));
    }
    let mut reader = Reader { names: vec!["Sheet1".into()], index: 0, held: false, done: false, generation: 1 };
    let mut collector = WorksheetNameCollector::new(NameLanguage::English);
    collector.advance(&mut reader, 1).unwrap();
    reader.generation = 2;
    assert!(collector.advance(&mut reader, 1).is_err());
    collector.cancel();
    assert_eq!(collector.advance(&mut reader, 1).unwrap().1, NameSelection::Cancelled);
    let mut reader = Reader { names: vec!["Sheet1".into()], index: 0, held: false, done: false, generation: 1 };
    let mut collector = WorksheetNameCollector::new(NameLanguage::English);
    while !matches!(collector.advance(&mut reader, 1).unwrap().1, NameSelection::Complete(_)) {}
    reader.generation = 2;
    assert!(collector.advance(&mut reader, 0).is_err());
    println!("bounded worksheet names, collision paging, source change and cancellation verified");
}
