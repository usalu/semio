"""🧪 Exercise the authored checkpoint compiler unit and independent byte fixture."""
import base64
import json
import os
from pathlib import Path
import subprocess
import tempfile
import tomllib

workspace = Path(__file__).resolve().parents[7]
replica = workspace / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica"
state = replica / "💾️state"
hash_owner = workspace / "🧰️framework/🔨️modules/🔏️hash/🦀️.rs"
channel = tomllib.loads((workspace / "rust-toolchain.toml").read_text())["toolchain"]["channel"]
compiler = Path.home() / ".rustup" / "toolchains" / (channel + "-aarch64-apple-darwin") / "bin/rustc"
sdk = Path("/Library/Developer/CommandLineTools/SDKs/MacOSX.sdk")
assert compiler.is_file() and sdk.is_dir()
layout = json.loads((state / "🧬️schema/🔣️.json").read_text())["definitions"]["Layout"]["const"]
fixtures = state / "🧪️tests/🧫️fixtures"
stream = json.loads((fixtures / "stream-checkpoint.json").read_text())
fixture = json.loads((fixtures / "🔣️.json").read_text())["checkpoints"][0]
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="replica-checkpoint-", dir=generated) as scratch:
    work = Path(scratch)
    (work / "fixture.ckp").write_bytes(base64.b64decode(fixture["base64"], validate=True))
    harness = work / "harness.rs"
    harness.write_text(r'''
#[path = HASH_OWNER] mod hash_owner;
pub use hash_owner::{Sha256, hex_lower};
extern crate self as semio_framework_hash;
#[path = CHECKPOINT_OWNER] mod checkpoint;
use checkpoint::{Checkpoint, Part, PartBytes, read_checkpoint, write_checkpoint_kept};
use std::{borrow::Cow, cell::Cell, fs, io, path::PathBuf};
#[derive(Debug)]
enum Error { Corrupt(&'static str), Killed, Cancelled, Io(io::Error) }
impl From<io::Error> for Error { fn from(value: io::Error) -> Self { Self::Io(value) } }
fn layout(key: &str) -> u64 { match key { LAYOUT _ => panic!("{key}") } }
fn magic(key: &str) -> &'static [u8] { match key { MAGIC _ => panic!("{key}") } }
fn main() {
    let dir = PathBuf::from(std::env::args_os().nth(1).unwrap());
    let (active, previous, partial) = (dir.join("state.ckp"), dir.join("state.ckp.prev"), dir.join("partial"));
    let (header, parts) = read_checkpoint(&dir.join("fixture.ckp"), &|_| true).unwrap().unwrap();
    let old = Checkpoint { generation: header.generation, paths: header.paths, files: header.files, queue: header.queue,
        parts: parts.iter().map(|(name, bytes)| Part { name: name.clone(), bytes: PartBytes::Bytes(Cow::Borrowed(bytes)) }).collect() };
    checkpoint::write_checkpoint(&active, &partial, &old, None, &|| false).unwrap();
    let initial = fs::read(&active).unwrap();
    assert_eq!(initial, fs::read(dir.join("fixture.ckp")).unwrap());
    let rows: Vec<u16> = VALUES.into_iter().cycle().take(ROW_COUNT).collect();
    let pages = [vec![1,2,3], vec![4,5,6]];
    let next = Checkpoint {generation: 2, paths: 3, files: 2, queue: 1, parts: vec![
        Part { name: "book.lengths".into(), bytes: PartBytes::U16(Cow::Borrowed(&rows)) },
        Part { name: "book.pages".into(), bytes: PartBytes::Pages {pages: &pages, last_bytes: 2} },
    ]};
    let polls = Cell::new(0);
    let cancel = || { polls.set(polls.get()+1); polls.get()==3 };
    assert!(matches!(write_checkpoint_kept(&active,&partial,&next,None,&cancel,Some(&previous)),Err(Error::Cancelled)));
    assert_eq!(fs::read(&active).unwrap(),initial);
    assert!(!partial.exists() && !previous.exists());
    assert!(matches!(write_checkpoint_kept(&active,&partial,&next,Some(CUT),&||false,Some(&previous)),Err(Error::Killed)));
    assert_eq!(fs::read(&active).unwrap(),initial);
    assert!(!previous.exists());
    let torn=fs::read(&partial).unwrap();
    assert_eq!(torn.len(),96+CUT as usize);
    assert_eq!(hex_lower(&Sha256::digest(&torn)),CUT_HASH);
    write_checkpoint_kept(&active,&partial,&next,None,&||false,Some(&previous)).unwrap();
    assert_eq!(fs::read(&previous).unwrap(),initial);
    assert!(!partial.exists());
    let payload=fs::read(&active).unwrap();
    assert_eq!(hex_lower(&Sha256::digest(&payload)),FULL_HASH);
    assert!(read_checkpoint(&active,&|_|true).is_ok());
    println!("original {} bytes, streamed {} bytes, torn {} bytes, cancellation at third poll",initial.len(),payload.len(),torn.len());
}
'''.replace("HASH_OWNER",json.dumps(str(hash_owner),ensure_ascii=False))
        .replace("CHECKPOINT_OWNER",json.dumps(str(state / "📸️checkpoint/🦀️.rs"),ensure_ascii=False))
        .replace("LAYOUT", "".join(f'"{key}" => {value},' for key,value in layout.items() if isinstance(value,int)))
        .replace("MAGIC", "".join(f'"{key}" => b"{value}",' for key,value in layout.items() if isinstance(value,str)))
        .replace("VALUES",str(stream["values"]))
        .replace("ROW_COUNT",str(stream["rows"]))
        .replace("CUT_HASH",json.dumps(stream["cutSha256"]))
        .replace("FULL_HASH",json.dumps(stream["sha256"]))
        .replace("CUT",str(stream["cutAfter"])))
    env = {**os.environ,"SDKROOT":str(sdk),"TMPDIR":str(work)}
    binary = work / "check"
    subprocess.run([compiler,"--edition=2021","-Zthreads=1","-Ccodegen-units=1","-Cdebuginfo=0","-Awarnings",harness,"-o",binary],
                   check=True,env=env,timeout=30)
    subprocess.run([binary,work],check=True,env=env,timeout=5)
