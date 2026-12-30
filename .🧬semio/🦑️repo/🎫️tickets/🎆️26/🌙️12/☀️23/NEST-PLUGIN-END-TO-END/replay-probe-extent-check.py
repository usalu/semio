from pathlib import Path
import re, sqlite3, subprocess, tempfile
framework=Path('🧰️framework/🔨️modules/📡️replication')
ids=(framework/'🆔️ids/🦀️.rs').read_text()
causal=(framework/'🚪️io/💾️binary/🔗️causal/🦀️.rs').read_text()
canonical=(framework/'🚪️io/📝️text/🧵️canonical/🔏️seal/🦀️.rs').read_text()
probe=next(Path('🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🔭️derived-replay').rglob('🔏️replay-probe/🦀️.rs')).read_text()
assert 'DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES: usize = semio_framework_replication_ids::EDIT_MAXIMUM_BYTES' in causal
assert 'CANONICAL_EDIT_MAXIMUM_BYTES:u64=semio_framework_replication_ids::EDIT_MAXIMUM_BYTES as u64' in canonical
bound=re.search(r'pub const EDIT_MAXIMUM_BYTES: usize = ([0-9 *]+);', ids).group(1)
guard=probe.split('if incoming.diff.payload.retained_bytes().len() > ',1)[1].split(' {',1)[0]
maximum=re.search(r'let maximum = (semio_os_spr::DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES);',probe).group(1)
assert guard == maximum
with sqlite3.connect(':memory:') as db:
    limit, = db.execute('select 64 * 1024 * 1024').fetchone()
    cases=[(0,False),(limit,False),(limit+1,True)]
    for size, rejected in cases:
        result,capacity=db.execute('select ? > ?, ? * 2 + 1024 * 1024',(size,limit,limit)).fetchone()
        assert bool(result)==rejected and capacity==135266304
source=r'''
mod semio_os_spr { pub const DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES: usize = __BOUND__; }
fn check(size:usize)->(bool,usize) {
 let maximum = __MAX__;
 (size > __GUARD__, maximum.saturating_mul(2).saturating_add(1024 * 1024))
}
fn main(){ for (size,refused) in [(0,false),(semio_os_spr::DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES,false),(semio_os_spr::DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES+1,true)] {let (actual,capacity)=check(size);assert_eq!(actual,refused);assert_eq!(capacity,135266304);} }
'''.replace('__BOUND__',bound).replace('__MAX__',maximum).replace('__GUARD__',guard)
generated=Path(__file__).parent/'🗑️generated';generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as d:
 d=Path(d); (d/'check.rs').write_text(source)
 subprocess.run(['rustup','run','stable','rustc','--edition=2021',str(d/'check.rs'),'-o',str(d/'check')],check=True)
 subprocess.run([str(d/'check')],check=True)
print('Canonical operation bound linkage and inclusive boundary agree with SQLite.')
