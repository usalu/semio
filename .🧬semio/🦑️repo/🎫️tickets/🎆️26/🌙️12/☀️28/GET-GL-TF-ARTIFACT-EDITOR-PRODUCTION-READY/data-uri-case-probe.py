"""🧪️ Compile and exercise the real dependency-free glTF data URI module."""

import json
from pathlib import Path
import subprocess
import sys
import tempfile


HARNESS = r"""
const B64_TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

#[path = MODULE]
mod codec;
use codec::{DataUriEncoding, DataUriHeader, DataUriLimitError, decode_data_uri_at_most, is_valid_data_uri};

fn main() {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    for row in arguments.chunks_exact(4) {
        let [uri, encoding, payload, decoded_hex] = row else { unreachable!() };
        let expected = if encoding == "base64" { DataUriEncoding::Base64 } else { DataUriEncoding::Percent };
        for budget in [1, 2, 7, 17, 4096] {
            let mut cursor = DataUriHeader::start(uri).unwrap();
            let layout = loop {
                let step = cursor.advance(uri, budget);
                assert!(step.scanned <= budget);
                if let Some(layout) = step.result.unwrap() { break layout; }
            };
            assert_eq!(layout.encoding, expected, "{uri}");
            assert_eq!(&uri[layout.payload_start..], payload);
        }
        let bytes = (0..decoded_hex.len()).step_by(2)
            .map(|start| u8::from_str_radix(&decoded_hex[start..start + 2], 16).unwrap())
            .collect::<Vec<_>>();
        assert!(is_valid_data_uri(uri));
        assert_eq!(decode_data_uri_at_most(uri, bytes.len()).unwrap().unwrap(), bytes);
        if let Some(short) = bytes.len().checked_sub(1) {
            assert!(matches!(decode_data_uri_at_most(uri, short), Err(DataUriLimitError::ExceedsLimit)));
        }
    }
}
"""


def main():
    directory = Path(sys.argv[1]).resolve()
    fixture = json.loads((directory / "🧪️tests" / "header.json").read_text())
    rows = [row for row in fixture if "decodedHex" in row]
    ticket_output = Path(__file__).parent / "🗑️generated"
    with tempfile.TemporaryDirectory(dir=ticket_output) as scratch:
        root = Path(scratch)
        source = root / "probe.rs"
        executable = root / ("probe.exe" if sys.platform == "win32" else "probe")
        module = json.dumps(str(directory / "🦀️.rs").replace("\\", "/"), ensure_ascii=False)
        source.write_text(HARNESS.replace("MODULE", module), encoding="utf-8")
        subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2024",
                        "-A", "dead_code", str(source), "-o", str(executable)], check=True)
        args = [value for row in rows
                for value in (row["header"] + row["tail"], row["encoding"], row["payload"], row["decodedHex"])]
        subprocess.run([executable, *args], check=True)
    print(f"Compiled glTF data URI module passed {len(rows)} mixed-case cases.")


if __name__ == "__main__":
    main()
