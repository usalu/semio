from pathlib import Path
import hashlib,json
T=Path(__file__).parent;p=T/'🗑️generated'/'native-packet-mount';h=json.loads((p/'inputs.json').read_text())
for k,v in h.items():
 data=Path(v['path']).read_bytes() if 'path' in v else (p/k).read_bytes()
 assert hashlib.sha256(data).hexdigest()==v['sha256'],k
s=(p/'counted-packet.rs').read_text();f=(p/'fixture.rs').read_text();r=(p/'raw-packet.rs').read_text()
def extract(text,key):
 i=text.index(key);start=text.index('{',i);n=1;j=start+1
 while n:
  if text[j]=='{':n+=1
  if text[j]=='}':n-=1
  j+=1
 return text[i:j]
for k in ('pub fn admit_coordinator','pub fn advance_coordinator','pub fn close_coordinator','pub fn close_packet'):assert extract(s,k) in f
assert 'if self.coordinator.is_some(){return self.close_coordinator(effect)}' in extract(s,'pub fn close_packet')
assert 'self.driver.as_ref()' in extract(r,'pub fn with_native') and 'OriginalJsonPacketDriver::receive(' not in extract(r,'pub fn with_native')
print(json.dumps({'exact_inputs':'ok','fixture_uses_seam':'ok','child_before_parent':'ok','verified_driver_reused':'ok'}))
