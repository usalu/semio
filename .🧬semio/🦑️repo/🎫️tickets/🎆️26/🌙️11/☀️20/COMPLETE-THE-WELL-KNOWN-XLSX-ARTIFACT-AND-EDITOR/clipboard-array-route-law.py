from pathlib import Path
import hashlib,json
T=Path(__file__).parent; p=T/'🗑️generated'/'paste-array-route'
def digest(s):return hashlib.sha256(s).hexdigest()
def body(s,name):
 marker='fn '+name+'('; i=s.find(marker)
 if i<0:raise Exception('missing '+name)
 start=s.index('{',i);n=1;j=start+1
 while n:
  if s[j]=='{':n+=1
  if s[j]=='}':n-=1
  j+=1
 return s[i:j]
base=(p/'base-coordinator.rs').read_text();candidate=(p/'coordinator.rs').read_text()
for name in ['route_begin','route_next','route_ack','retire_route','route_close','take_cell','borrow_cell','release_cell','cell_count','dimensions','coverage_begin','coverage_advance','coverage_query_begin','coverage_query_matches','coverage_query_advance','coverage_query_close','coverage_close']:
 if ('fn '+name+'(') in base:assert body(base,name)==body(candidate,name),name
for name in ['packet_consumer.rs','cell_depot.rs','coordinator.rs']:
 c=(p/name).read_text(); assert 'take_accepted_array' in c and 'ArrayReady' in c
s=(p/'array_assembler.rs').read_text();assert 'if matches!(self.phase,Phase::DropDeclaration){return Ok' in s and 'self.phase=Phase::DropNum(0)' in s
files=['array_assembler.rs','array_item_stream.rs','packet_consumer.rs','cell_depot.rs','coordinator.rs','🦀️.rs','accepted-array.rs']
h={n:{'base':digest((p/('base-'+n)).read_bytes()) if (p/('base-'+n)).exists() else None,'candidate':digest((p/n).read_bytes())} for n in files}
(p/'inputs.json').write_text(json.dumps(h,indent=2,ensure_ascii=False))
print(json.dumps({'unchanged_route_methods':'passed','array_event':'passed','files':len(h)}))
