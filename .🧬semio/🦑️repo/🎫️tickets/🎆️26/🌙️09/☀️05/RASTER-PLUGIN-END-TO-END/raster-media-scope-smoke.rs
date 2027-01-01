#[path = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🎚️media-port-scope/🦀️.rs"]
mod scope;

fn main() {
    for input in std::env::args().skip(1) {
        match scope::parse_media_export_port(&input) {
            Ok((port, Some((window, generation)))) => {
                match scope::qualify_media_export_port(port, window, generation) {
                    Ok(canonical) if canonical == input => println!("valid\t{generation}\t{port}\t{window}"),
                    _ => panic!("qualified port did not round-trip"),
                }
            }
            Ok((port, None)) => println!("plain\t{port}"),
            Err(_) => println!("invalid"),
        }
    }
}
