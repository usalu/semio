#[path = "../../../../../../../✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/⚡️idf/🔤️.rs"]
mod lexical;
fn split_records(source: &str, width: usize) -> Result<Vec<lexical::IdfRecord>, String> {
    let mut lexer = lexical::IdfRecordLexer::default();
    let mut start = 0;
    for (offset, _) in source.char_indices() {
        if offset - start >= width {
            lexer.push(&source[start..offset])?;
            start = offset;
        }
    }
    lexer.push(&source[start..])?;
    lexer.finish()
}

fn main() {
    let text = std::fs::read_to_string(std::env::args_os().nth(1).unwrap()).unwrap();
    let direct = lexical::parse_records(&text);
    for width in [1, 3, 17, 4096] {
        assert_eq!(split_records(&text, width), direct, "byte width {width}");
    }
    if text.len() <= 256 {
        for (split, _) in text.char_indices() {
            let mut lexer = lexical::IdfRecordLexer::default();
            let split_result = lexer.push(&text[..split]).and_then(|_| lexer.push(&text[split..])).and_then(|_| lexer.finish());
            assert_eq!(split_result, direct, "split at byte {split}");
        }
    }
    match direct {
        Ok(records) => print!("{}", lexical::write_records(&records).unwrap()),
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }
}
