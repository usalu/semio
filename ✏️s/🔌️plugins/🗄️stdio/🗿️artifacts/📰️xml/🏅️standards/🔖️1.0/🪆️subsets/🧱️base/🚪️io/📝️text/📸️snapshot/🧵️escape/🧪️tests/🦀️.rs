#[path = "../🦀️.rs"]
mod escape;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = match args[1].as_str() {
        "text" => escape::EscapeMode::Text,
        "attribute" => escape::EscapeMode::Attribute,
        _ => panic!("unknown mode"),
    };
    for size in 1..=8 {
        let mut cursor = escape::EscapeCursor::new(mode);
        let mut result = Vec::new();
        let mut chunk = [0; 8];
        while !cursor.is_done(&args[2]) {
            let count = cursor.write(&args[2], &mut chunk[..size]);
            assert!(count > 0 && count <= size);
            result.extend_from_slice(&chunk[..count]);
        }
        assert_eq!(result, args[3].as_bytes());
        assert_eq!(cursor.write(&args[2], &mut chunk), 0);
    }
}
