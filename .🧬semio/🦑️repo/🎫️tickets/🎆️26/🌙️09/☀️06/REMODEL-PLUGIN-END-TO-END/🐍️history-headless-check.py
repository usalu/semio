from pathlib import Path
import json
import re
import shutil
import subprocess

root = Path.cwd()
ticket = root / '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END'
source = root / '🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🗂️file/🦀️.rs'
text = source.read_text()
method = re.search(r' pub fn verified_headless_source<S:[^\n]+', text)
assert method and 'super::REC_HEAD if frame.flags()&2==0=>{self.saw_head=true;self.frame=None;None}' in text
cases = json.loads((ticket / '🧫️history-headless-witness.json').read_text())['cases']
boolean = lambda value: str(value).lower()
checks = []
for case in cases:
    identity = 1 if case['same'] else 2
    checks.append('assert_eq!(Decoder{ready:%s,saw_head:%s,source:Identity{address:1,extent:%s},range:(%s,%s)}.verified_headless_source(&Source(Identity{address:%s,extent:%s})),%s);' % (boolean(case['ready']), boolean(case['head']), case['extent'], case['start'], case['end'], identity, case['extent'], boolean(case['expected'])))
program = '''#[derive(Clone,Copy,PartialEq,Eq)] struct Identity {address:usize,extent:usize}
trait RetainedWireByteSource {fn original_source_identity(&self)->Identity;}
struct Source(Identity); impl RetainedWireByteSource for Source {fn original_source_identity(&self)->Identity{self.0}}
struct Decoder {ready:bool,saw_head:bool,source:Identity,range:(usize,usize)}
impl Decoder {fn is_ready(&self)->bool{self.ready}
''' + method.group() + '\n}\nfn main(){\n' + '\n'.join(checks) + '\n}\n'
output = ticket / '🗑️generated/p'
output.mkdir(parents=True, exist_ok=True)
path = output / 'history-headless-check.rs'
path.write_text(program)
subprocess.run([shutil.which('rustc'), '--crate-name', 'history_headless_check', str(path), '-o', str(output / 'history-headless-check')], check=True, timeout=30)
subprocess.run([str(output / 'history-headless-check')], check=True, timeout=10)
print('exact decoder predicate: neutral source-bound vectors passed')
