from pathlib import Path
import hashlib,json
T=Path(__file__).parent;p=T/'🗑️generated'/'native-packet-array';h=json.loads((p/'inputs.json').read_text());assert hashlib.sha256(Path(h['base']['path']).read_bytes()).hexdigest()==h['base']['sha256'];assert hashlib.sha256((p/'counted-packet.rs').read_bytes()).hexdigest()==h['candidate']['sha256'];assert hashlib.sha256(Path(h['packetArchive']['path']).read_bytes()).hexdigest()==h['packetArchive']['sha256'];s=(p/'counted-packet.rs').read_text();f=(p/'fixture.rs').read_text()
def extract(text,key):
 i=text.index(key);b=text.index('{',i);n=1;j=b+1
 while n:
  if text[j]=='{':n+=1
  if text[j]=='}':n-=1
  j+=1
 return text[i:j]
for k in ('pub fn take_array','pub fn array_info','fn begin_closing','fn close_array','pub fn close_coordinator','pub fn close_packet','pub fn advance_coordinator'):assert extract(s,k) in f
assert 'if self.closing' in extract(s,'pub fn advance_coordinator') and 'PacketCoordinatorStep::ArrayReady' in extract(s,'pub fn advance_coordinator')
for k in ('pub fn close_coordinator','pub fn close_packet'):
 part=extract(s,k);assert part.index('begin_closing(effect)')<part.index('close_array(effect)')
print(json.dumps({'exact_inputs':'ok','owned_receipt':'ok','cancel_latch':'ok','source_order':'ok'}))
