from pathlib import Path
import json
import os
import subprocess
import sys

ticket = Path(__file__).parent
editor = Path(sys.argv[1])
hash_source = Path("🧰️framework/🔨️modules/🔏️hash/🦀️.rs")
owner = editor / "📤️export-tool-job/🔗️asset-source/🪪️image-digest"
fixture = json.loads((owner / "🧪️tests/🔣️.json").read_text())
module = json.dumps(str((owner / "🦀️.rs").resolve()), ensure_ascii=False)
cases = ",".join(
    f'("{c["id"]}",{c["flip"] if "flip" in c else "-1"},{c.get("truncate", 0)},'
    f'{str(c["accepted"]).lower()},"{c["digest"]}")'
    for c in fixture["cases"]
)
length, multiplier, offset = (fixture[key] for key in ("length", "multiplier", "offset"))
harness = f"""
#[path = {module}]
mod image_digest;
use image_digest::OriginalImageDigest;
fn from_hex(text: &str) -> [u8;32] {{
    std::array::from_fn(|i| u8::from_str_radix(&text[i*2..i*2+2],16).unwrap())
}}
fn main() {{
    let all: Vec<u8> = (0..{length}).map(|at| ((at/256) ^ (at*{multiplier}+{offset})) as u8).collect();
    let expected = from_hex("{fixture["address"]}");
    for (name, flip, truncate, accepted, digest) in [{cases}] {{
        let mut bytes = all[..all.len()-truncate].to_vec();
        if flip >= 0 {{ bytes[flip as usize] ^= 128; }}
        let mut whole = semio_framework_hash::Hasher::new();
        whole.update(&bytes);
        assert_eq!(whole.finalize().as_bytes(), &from_hex(digest));
        for width in {fixture["pageWidths"]} {{
            let mut verify = OriginalImageDigest::new(expected);
            let mut chunks = bytes.chunks(width).peekable();
            while let Some(chunk) = chunks.next() {{
                let progress = verify.advance(bytes.len(), chunk);
                if chunks.peek().is_some() {{
                    assert_eq!(progress, Ok(()));
                    assert!(!verify.verified());
                }} else {{
                    assert_eq!(progress.is_ok(), accepted, "{{name}}");
                }}
            }}
            assert_eq!(verify.offset(), bytes.len());
            assert_eq!(verify.verified(), accepted);
        }}
        println!("{{name}}: {{accepted}}");
    }}
}}
"""
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
library = generated / "libsemio_framework_hash.rlib"
binary = generated / ("original-image-digest-probe.exe" if os.name == "nt" else "original-image-digest-probe")
rustc = ["rustup", "run", "nightly-2026-07-20", "rustc"]
try:
    subprocess.run([*rustc, "--edition=2021", "--crate-name=semio_framework_hash", "--crate-type=rlib", "-o", str(library), str(hash_source)], check=True)
    subprocess.run([*rustc, "--edition=2024", "--extern", f"semio_framework_hash={library}", "-o", str(binary), "-"], input=harness, text=True, check=True)
    subprocess.run([str(binary.resolve())], check=True)
finally:
    binary.unlink(missing_ok=True)
    library.unlink(missing_ok=True)
