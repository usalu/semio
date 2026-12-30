from pathlib import Path
import json
import sqlite3
import subprocess
import tempfile

root = Path('🧰️framework/🔨️modules/⏯️tool-run')
module = next(root.rglob('🌊️stream/🦀️.rs'))
fixture = json.loads((module.parent / '🧪️tests/🧫️fixtures/🔣️.json').read_text())
source = module.read_text()
a = source.index('#[derive(Clone,Copy)]\npub struct ToolRunPayloadView')
implementation = source[a:source.index('\n#[path=', a)]
program = r'''
use std::{cell::Cell, io::Read};
const TOOL_RUN_PAYLOAD_READ_BYTES: usize = 64;
struct Pages { rows: Vec<Vec<u8>>, lookups: Cell<usize> }
impl Pages {
    fn len(&self) -> usize { self.rows.len() }
    fn get(&self, page: usize) -> Option<&Vec<u8>> {
        self.lookups.set(self.lookups.get() + 1);
        self.rows.get(page)
    }
}
struct ToolRunPayloadStream {
    publication: u64, total_bytes: usize, received_bytes: usize, chunk_bytes: usize, pages: Pages,
}
IMPLEMENTATION
fn main() {
    let args: Vec<usize> = std::env::args().skip(1).map(|arg| arg.parse().unwrap()).collect();
    let (stride, length, width, truncate) = (args[0], args[1], args[2], args[3] != 0);
    let bytes: Vec<u8> = (0..length).map(|index| ((index * 17 + 3) % 251) as u8).collect();
    let mut pages: Vec<_> = bytes.chunks(stride).map(|page| page.to_vec()).collect();
    if truncate { pages.pop(); }
    let stream = ToolRunPayloadStream {
        publication: 1, total_bytes: length, received_bytes: length, chunk_bytes: stride,
        pages: Pages { rows: pages, lookups: Cell::new(0) },
    };
    let view = ToolRunPayloadView { source: &stream };
    let mut reader = view.reader().unwrap();
    let mut buffer = vec![0; width];
    loop {
        match reader.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => {
                for byte in &buffer[..count] { print!("{byte:02x}"); }
            }
            Err(_) => {
                assert!(reader.read(&mut buffer).is_err(), "a failed refill must not yield buffered bytes later");
                print!("\nunavailable");
                return;
            }
        }
    }
    print!("\n{}", stream.pages.lookups.get());
}
'''
generated = Path(__file__).parent / '🗑️generated'
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch, sqlite3.connect(':memory:') as oracle:
    path = Path(scratch)
    driver = path / 'test.rs'
    driver.write_text(program.replace('IMPLEMENTATION', implementation))
    executable = path / 'test'
    subprocess.run(['rustup', 'run', 'stable', 'rustc', '--edition', '2021', str(driver), '-o', str(executable)], check=True)
    total = 0
    for stride, size in [(1, 119), (7, 147), (64, 129), (65536, 65569), (65536, 63)]:
        data = bytes((index * 17 + 3) % 251 for index in range(size))
        expected = oracle.execute('select lower(hex(?))', (data,)).fetchone()[0]
        expected_lookups = sum((min(start + 64, size) - 1) // stride - start // stride + 1 for start in range(0, size, 64))
        for width in fixture['readerWidths']:
            raw = subprocess.check_output([str(executable), str(stride), str(size), str(width), '0'], text=True)
            content, lookups = raw.splitlines()
            assert content == expected and int(lookups) == expected_lookups, (stride, size, width, lookups)
            total += 1
    assert subprocess.check_output([str(executable), '64', '129', '64', '1'], text=True).endswith('\nunavailable')
print(f'{total} paged read cases match the SQLite bytes and expected page lookup counts; refill retries stay consistent')
