from pathlib import Path
import re
import sqlite3
import subprocess
import tempfile

root = Path('🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️backbone')
inbox = (root / '📥️atomic-inbox.rs').read_text()
function = re.search(r'pub fn parse_mutation_hot_source<.*?\n\}', inbox, re.S)[0]
assert 'pub const BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES: usize = semio_os_spr::DOCUMENT_BACKBONE_BATCH_MAXIMUM_BYTES;' in (root / '🦀️.rs').read_text()
code = '''
mod semio_os_spr {
    pub struct SourceIdentity { pub extent: usize }
    pub trait RetainedWireByteSource {
        fn original_source_identity(&self) -> SourceIdentity;
        fn byte_at(&self, index: usize) -> Option<u8>;
    }
}
enum VcsError { InverseRefused(()) }
fn invalid() {}
const BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES: usize = 16;
mod outer {
    use crate::{invalid, semio_os_spr, VcsError};
    pub mod inbox {
        use super::*;
        METHOD
    }
}
use std::cell::Cell;
struct Source { bytes: Vec<u8>, reads: Cell<usize> }
impl semio_os_spr::RetainedWireByteSource for Source {
    fn original_source_identity(&self) -> semio_os_spr::SourceIdentity {
        semio_os_spr::SourceIdentity { extent: self.bytes.len() }
    }
    fn byte_at(&self, index: usize) -> Option<u8> {
        self.reads.set(self.reads.get() + 1);
        self.bytes.get(index).copied()
    }
}
fn main() {
    let source = Source {
        bytes: std::env::args().skip(1).map(|byte| byte.parse().unwrap()).collect(),
        reads: Cell::new(0),
    };
    let result = outer::inbox::parse_mutation_hot_source(&source).ok();
    println!("{} {}", result.map_or(-1, |start| start as i32), source.reads.get());
}
'''.replace('METHOD', function)
generated = Path(__file__).parent / '🗑️generated'
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch, sqlite3.connect(':memory:') as oracle:
    source = Path(scratch) / 'probe.rs'
    binary = Path(scratch) / 'probe'
    source.write_text(code)
    subprocess.run(['rustup', 'run', 'stable', 'rustc', '--edition', '2021', str(source), '-o', str(binary)], check=True)
    prefix = bytes([1, 1, 0, 1, 0, 8])
    for packet, expected_reads in [
        (prefix + bytes([0]), 7),
        (prefix + bytes([9]) + bytes(9), 7),
        (prefix + bytes([10]) + bytes(10), 0),
        (prefix + bytes([2]) + bytes(1), 7),
        (bytes([0]) + prefix[1:] + bytes([0]), 1),
    ]:
        (expected,) = oracle.execute(
            "select case when length(?1) <= 16 and substr(?1,1,6) = ?2 and substr(?1,7,1) = cast(char(length(?1)-7) as blob) then 7 else -1 end",
            (packet, prefix)
        ).fetchone()
        result = subprocess.check_output([str(binary), *map(str, packet)], text=True)
        assert tuple(map(int, result.split())) == (expected, expected_reads), (packet, result, expected)
print('Nested atomic inbox compiles with the canonical transport limit and refuses oversized input before reading it')
