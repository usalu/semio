#[derive(Debug, PartialEq, Eq)]
enum ValueRefusalKind { InvalidValue }
#[derive(Debug)]
struct ValueError { kind: ValueRefusalKind, _message: &'static str }
impl ValueError {
    fn literal(kind: ValueRefusalKind, message: &'static str) -> Self {
        Self { kind, _message: message }
    }
}
type TextReadIdentity = (u8, usize, usize, usize, usize, u8);
#[path = "../../../../../../../../🧰️framework/🔨️modules/🌱️value/📝️text/📦️paged/🔣️indexed/🦀️.rs"]
mod indexed;

fn hex(input: &str) -> Vec<u8> {
    input.as_bytes().chunks_exact(2).map(|pair| {
        u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()
    }).collect()
}

fn projected(source: indexed::IndexedText<'_>) -> Vec<u8> {
    assert_eq!(source.is_empty(), source.len() == 0);
    assert_eq!(source.byte_at(source.len()).unwrap(), None);
    assert_eq!(source.view_identity(), source.identity());
    (0..source.len()).map(|offset| source.byte_at(offset).unwrap().unwrap()).collect()
}

fn main() {
    let path = std::env::args_os().nth(1).unwrap();
    let cases = std::fs::read_to_string(path).unwrap();
    for case in cases.lines() {
        let fields = case.split('\t').collect::<Vec<_>>();
        let input = hex(fields[2]);
        let prefix_bytes = hex(fields[1]);
        let prefix = std::str::from_utf8(&prefix_bytes).unwrap();
        let wanted = hex(fields[3]);
        let project = |limit| match fields[0] {
            "bytes" => indexed::IndexedText::base64(prefix, &input, limit),
            "signed" => indexed::IndexedText::decimal(prefix, std::str::from_utf8(&input).unwrap(), limit),
            _ => indexed::IndexedText::prefixed(prefix, std::str::from_utf8(&input).unwrap(), limit),
        };
        let source = project(wanted.len()).unwrap();
        assert_eq!(projected(source), wanted);
        assert_eq!(source.identity(), project(wanted.len()).unwrap().identity());
        if !wanted.is_empty() {
            assert!(project(wanted.len() - 1).is_err());
        }
    }
    let first = String::from("12x");
    let other = first.clone();
    let bad = indexed::IndexedText::decimal("#", &first, 4).unwrap();
    assert!(matches!(bad.byte_at(3), Err(error) if error.kind == ValueRefusalKind::InvalidValue));
    assert_ne!(bad.identity(), indexed::IndexedText::decimal("#", &other, 4).unwrap().identity());
    assert_ne!(bad.identity(), indexed::IndexedText::prefixed("#", &first, 4).unwrap().identity());
    assert_ne!(bad.identity(), indexed::IndexedText::decimal("", &first, 4).unwrap().identity());
    assert!(indexed::IndexedText::decimal("#", "-", 8).is_err());
    println!("{} differential cursor cases matched the Python oracle", cases.lines().count());
}
