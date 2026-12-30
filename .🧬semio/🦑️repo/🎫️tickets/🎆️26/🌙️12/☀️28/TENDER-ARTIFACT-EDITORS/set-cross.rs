use semio_tender_sia::{decode_set, encode_set, encode_set_revision};
use semio_tendering::Tender;
use std::{env, fs, path::Path};

fn read(root: &Path, name: &str) -> Vec<u8> {
    fs::read(root.join(name)).unwrap_or_else(|error| panic!("{name}: {error}"))
}

fn reopen(source: &[u8], name: &str) -> Tender {
    decode_set(source).unwrap_or_else(|error| panic!("{name}: {error}"))
}

fn main() {
    let directory = env::args_os().nth(1).expect("Pass the generated folder path");
    let root = Path::new(&directory);
    let document = Tender::decode(&read(root, "document.json")).unwrap();
    let long = Tender::decode(&read(root, "long.json")).unwrap();
    match env::args().nth(2).as_deref() {
        Some("generate") => {
            for (runtime, expected) in [("browser", document), ("browser-long", long)] {
                let browser = format!("{runtime}.sia.zip");
                assert_eq!(reopen(&read(root, &browser), &browser), expected, "{browser}");
                let native = browser.replace("browser", "native");
                let bytes = encode_set(&expected).unwrap_or_else(|error| panic!("{native}: {error}"));
                assert_eq!(reopen(&bytes, &native), expected, "{native}");
                fs::write(root.join(native), bytes).unwrap();
            }
        }
        Some("revise") => {
            let external = Tender::decode(&read(root, "external.json")).unwrap();
            let revised = Tender::decode(&read(root, "revised.json")).unwrap();
            for runtime in ["browser", "native"] {
                let input = format!("{runtime}-external.sia.zip");
                let source = read(root, &input);
                assert!(decode_set(&read(root, &format!("{runtime}-bad.sia.zip"))).is_err());
                assert_eq!(reopen(&source, &input), external, "{input}");
                assert_eq!(encode_set_revision(&source, &external).unwrap(), source, "{input}");
                let new = encode_set_revision(&source, &revised)
                    .unwrap_or_else(|error| panic!("{input}: {error}"));
                let output = format!("{runtime}-revised.sia.zip");
                assert_eq!(reopen(&new, &output), revised, "{output}");
                fs::write(root.join(&output), new).unwrap();
                println!("Native reopened {input} and {output}");
            }
        }
        _ => panic!("Provide generate or revise"),
    }
}
