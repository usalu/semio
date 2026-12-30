import json, pathlib, subprocess
root = pathlib.Path.cwd()
ticket = pathlib.Path(__file__).parent
source = root / '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️backbone/📥️atomic-inbox.rs'
text = source.read_text()
section = text[text.index('fn parse_mutation_hot_indexed'):text.index('\nfn parse_atomic_hot')]
fixture = json.loads((source.parent / 'replay-frame.json').read_text())
prelude = '''#![allow(dead_code, non_snake_case)]
const BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES: usize = 2 * 1024 * 1024;
#[derive(Debug)] enum VcsError { InverseRefused(()) }
fn invalid() {}
mod semio_os_spr {
    pub struct Identity { pub extent: usize }
    pub trait RetainedWireByteSource {
        fn original_source_identity(&self) -> Identity;
        fn byte_at(&self, index: usize) -> Option<u8>;
    }
}
struct Paged<'a> { bytes: &'a [u8], extent: usize, missing: Option<usize>, reads: std::cell::Cell<usize> }
impl semio_os_spr::RetainedWireByteSource for Paged<'_> {
    fn original_source_identity(&self) -> semio_os_spr::Identity { semio_os_spr::Identity { extent: self.extent } }
    fn byte_at(&self, index: usize) -> Option<u8> { self.reads.set(self.reads.get() + 1); if self.missing == Some(index) { None } else { self.bytes.get(index).copied() } }
}
'''
checks = []
for row in fixture['cases']:
    payload = bytes.fromhex(row['wire'])
    start = 'None' if row['start'] is None else f'Some({row["start"]})'
    data = ','.join(map(str, payload))
    checks.append(f'''{{ let bytes = [{data}]; let src = Paged {{ bytes: &bytes, extent: bytes.len(), missing: None, reads: std::cell::Cell::new(0) }}; assert_eq!(parse_mutation_hot(&bytes).ok(), {start}, {json.dumps(row['id'])}); assert_eq!(parse_mutation_hot_source(&src).ok(), {start}, {json.dumps(row['id'])}); assert!(src.reads.get() <= 10); }}''')
checks.append('''{ let bytes = [1,1,0,1,0,8,0]; let src = Paged { bytes: &bytes, extent: bytes.len(), missing: Some(3), reads: std::cell::Cell::new(0) }; assert!(parse_mutation_hot_source(&src).is_err()); let large = Paged { bytes: &bytes, extent: BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES + 1, missing: None, reads: std::cell::Cell::new(0) }; assert!(parse_mutation_hot_source(&large).is_err()); assert_eq!(large.reads.get(), 0); }''')
program = prelude + section + '\nfn main() {\n' + '\n'.join(checks) + '\n}\n'
out = ticket / '🗑️generated' / 'replay-header-check'
subprocess.run(['rustc', '--edition=2021', '-', '-o', str(out)], input=program, text=True, check=True)
subprocess.run([str(out)], check=True)
print(f'Actual parser functions: {len(fixture["cases"])} neutral fixture cases, paged parity, missing byte and lookup bounds passed')
