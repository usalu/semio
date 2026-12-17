"""🧪️ Register the verified cursor laws in the actual paged-list Rust package."""
from pathlib import Path
import hashlib
import json
import os
import subprocess
import sys
import zipfile

ticket=Path(__file__).resolve().parent
generated=ticket/'🗑️generated'
input_archive=generated/'owned-paged-octets-dec12.zip'
output_archive=generated/'owned-paged-octets-tested-dec12.zip'
source=(ticket/'test-paged-byte-owned-production-dec12.rs').read_text()
source=source.replace('use owned_byte_list::{PagedList,PagedByteOwnedCursor};','use super::{PagedList,PagedByteOwnedCursor};')
a=source.index('const SMALL:')
b=source.index('type Source',a)
source=source[:a]+'''fn fixture(name: &str) -> (usize, Vec<u8>) {
    let inputs: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let row = &inputs[name];
    let len = row["length"].as_u64().unwrap() as usize;
    let seed = row["seed"].as_u64().unwrap() as usize;
    let page = row["pageBytes"].as_u64().unwrap() as usize;
    (page, (0..len).map(|i| (i * seed) as u8).collect())
}

'''+source[b:]
source=source.replace('    let mut cuts = 0;', '    let (page, small) = fixture("cancellation");\n    let mut cuts = 0;')
source=source.replace('source(CANCELLATION_PAGE, SMALL)', 'source(page, &small)').replace('SMALL','small')
source=source.replace('    let mut source = source(BULK_PAGE,LARGE);', '    let (page, large) = fixture("bulk");\n    let mut source = source(page, &large);')
source=source.replace('[0; LARGE.len()]','vec![0; large.len()]').replace('LARGE','large')
fixture=(ticket/'paged-byte-owned-production-dec12.json').read_bytes()

with zipfile.ZipFile(input_archive) as archive:
    manifest=json.loads(archive.read('stage.json'))
    contents={name:archive.read('tree/'+name) for name in manifest['bases']}
cursor, = [name for name in contents if '📖️original-octets/' in name]
contents[cursor]+=b'\n'+'#[cfg(test)]\n#[path = "🧪️tests/🦀️.rs"]\nmod tests;\n'.encode()
test_root=str(Path(cursor).parent/'🧪️tests')
test=test_root+'/🦀️.rs'
recipe=test_root+'/🔣️.json'
for name in (test,recipe):
    assert not Path(name).exists(),name
    manifest['bases'][name]=None
contents[test]=source.encode()
contents[recipe]=fixture
manifest['id']='owned-paged-octets-tested-dec12'
with zipfile.ZipFile(output_archive,'x',zipfile.ZIP_DEFLATED) as archive:
    for name,data in contents.items():
        archive.writestr('tree/'+name,data)
    archive.writestr('stage.json',json.dumps(manifest,ensure_ascii=False))
with zipfile.ZipFile(output_archive) as archive:
    assert archive.testzip() is None
print(hashlib.sha256(output_archive.read_bytes()).hexdigest(),flush=True)

out=generated/'png-cursor-registered'
out.mkdir(exist_ok=True)
(out/'tests.rs').write_text(source)
(out/'🔣️.json').write_bytes(fixture)
native=generated/'png-cursor-native'
rust=Path('.cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc')
dep, = Path('.cache/b/r/m/u/l/p43afb/debug/build/serde_json/f02f1cc8e28e2438/out').glob('*.rlib')
args=[arg for p in (dep.with_suffix('.rmeta'),dep) for arg in ('--extern','serde_json='+str(p.resolve()))]
adapter='use owned_byte_list::{PagedList,PagedByteOwnedCursor};\n#[path='+json.dumps(str((out/'tests.rs').resolve()),ensure_ascii=False)+'] mod tests;'
binary=out/'proof'
subprocess.run([str(rust),'--edition=2024','--test','-A','warnings','-C','debuginfo=0',
    '-o',str(binary),'@'+str(native/'deps.rsp'),'-']+args,
    input=adapter,text=True,check=True,env={**os.environ,'TMPDIR':str(out.resolve())})
subprocess.run([str(binary),'--nocapture'],check=True)
