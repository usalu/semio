import json
from pathlib import Path
import random
import subprocess
import sys
import zlib

repo_root = Path.cwd()
source = repo_root / "🧰️framework/🔨️modules/🗜️deflate"
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
scratch = generated / "inflate-cursor"
scratch.mkdir(exist_ok=True)
code = """#![allow(dead_code)]
extern crate self as semio_framework_value;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueRefusalKind { AllocationFailed, InvariantViolated, OwnershipLimit }
#[derive(Default)]
pub struct RetirementDemand { pub depth: usize, pub release_bytes: usize }
"""
for name, path in [
    ("tables", "📋️errors-and-tables"),
    ("bits", "🔁️bit-io-and-huffman"),
    ("state", "🧱️inflate-state"),
    ("decoder", "🚰️inflater"),
]:
    module_path = json.dumps(str(source / path / "🦀️.rs"), ensure_ascii=False)
    code += f"#[path={module_path}] mod {name};\nuse {name}::*;\n"
code += r"""
fn run_retained(input: &[u8], maximum: usize, decoder: &mut Inflater) -> Vec<u8> {
    let (mut slot, mut at, mut output) = (None, 0, Vec::new());
    loop {
        if slot.is_none() && at < input.len() { slot = Some(input[at]); at += 1; }
        match decoder.advance(&mut slot, at == input.len()).unwrap() {
            InflateOutcome::NeedInput => assert!(at < input.len() || slot.is_some()),
            InflateOutcome::Wrote(byte) => {
                output.push(byte);
                assert!(output.len() <= maximum);
            }
            InflateOutcome::Done => return output,
        }
    }
}

fn main() {
    assert!(std::mem::size_of::<state::Phase>() <= 64);
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let mut retained = Inflater::try_new_retained(65536, 32768).unwrap();
    let reserved = retained.reserve_retained_history(32768).unwrap();
    assert_eq!(reserved.allocated_bytes, 32768);
    for pair in args.chunks_exact(2) {
        let input = std::fs::read(&pair[0]).unwrap();
        let expected = std::fs::read(&pair[1]).unwrap();
        assert_eq!(inflate(&input, expected.len()).unwrap(), expected);
        retained.reset_retained().unwrap();
        assert_eq!(run_retained(&input, expected.len(), &mut retained), expected);
    }
    assert_eq!(inflate(&[3], 0), Err(DeflateError::UnexpectedEnd));
    while !retained.retained_terminal_is_empty() { retained.close_retained_step(1, 32768); }
    assert_eq!(retained.retained_allocated_bytes(), 0);
    println!("{} cases decoded in both exact Rust paths; cursor holds {} bytes", args.len() / 2, std::mem::size_of::<state::Phase>());
}
"""
harness = scratch / "harness.rs"
harness.write_text(code)
executable = scratch / ("inflate-cursor.exe" if sys.platform == "win32" else "inflate-cursor")
compiler = [sys.argv[1]] if len(sys.argv) == 2 else ["repo", "tools", "exec", "--light", "rustup", "--", "run", "nightly-2026-07-20", "rustc"]
subprocess.run(compiler + ["--edition=2024", "--crate-name", "inflate_cursor_check", str(harness), "-o", str(executable)], check=True)
token = random.Random(2731)
random_bytes = bytes(token.randrange(256) for _ in range(2500))
repeated = b"GIS native map and terrain content position route polygon " * 421
cases = [(b"", bytes([3, 0]), 1)]
for raw, level, strategy, mode in [
    (random_bytes, 0, zlib.Z_DEFAULT_STRATEGY, 0),
    (repeated, 6, zlib.Z_FIXED, 1),
    (repeated, 6, zlib.Z_DEFAULT_STRATEGY, 2),
]:
    engine = zlib.compressobj(level=level, wbits=-15, strategy=strategy)
    cases.append((raw, engine.compress(raw) + engine.flush(), mode))
engine = zlib.compressobj(level=6, wbits=-15)
mixed = engine.compress(repeated) + engine.flush(zlib.Z_SYNC_FLUSH) + engine.compress(random_bytes) + engine.flush(zlib.Z_SYNC_FLUSH) + engine.compress(repeated) + engine.flush()
cases.append((repeated + random_bytes + repeated, mixed, 2))
argv = [str(executable)]
for index, (raw, stored, kind) in enumerate(cases):
    assert (stored[0] >> 1) & 3 == kind, (index, kind)
    assert zlib.decompress(stored, -15) == raw
    raw_path = scratch / f"{index}.raw"
    deflate_path = scratch / f"{index}.deflate"
    raw_path.write_bytes(raw)
    deflate_path.write_bytes(stored)
    argv.extend(map(str, (deflate_path, raw_path)))
subprocess.run(argv, check=True)
