from pathlib import Path
import hashlib,json
T=Path(__file__).parent;p=T/'🗑️generated'/'native-packet-seam';h=json.loads((p/'inputs.json').read_text())
for v in h['inputs'].values():assert hashlib.sha256(Path(v['path']).read_bytes()).hexdigest()==v['sha256']
for name,digest in h['outputs'].items():assert hashlib.sha256((p/name).read_bytes()).hexdigest()==digest
s=(p/'🦀️.rs').read_text();f=(p/'fixture.rs').read_text();raw=(p/'raw.rs').read_text()
def extract(text,key):
 i=text.index(key);b=text.index('{',i);n=1;j=b+1
 while n:
  if text[j]=='{':n+=1
  if text[j]=='}':n-=1
  j+=1
 return text[i:j]
for k in ('pub fn admit_packet','pub fn advance_packet','pub fn admit_coordinator','pub fn advance_coordinator','pub fn take_array','pub fn array_info','fn begin_closing','fn close_array','pub fn close_coordinator','pub fn close_packet','pub fn terminal_is_empty'):assert extract(s,k) in f
assert 'self.current(original,effect)' in extract(raw,'pub(super) fn authenticate')
assert 'OriginalJsonPacketDriver::receive(' not in extract(raw,'pub fn with_native')
assert 'self.source' not in s
layout=json.loads((p/'layout.json').read_text());assert layout['maxAbsolutePathBytes']<=256
print(json.dumps({'exact_inputs':'ok','borrowed_original':'ok','verified_driver':'ok','fixture_methods':'ok','path_limit':'ok'}))
