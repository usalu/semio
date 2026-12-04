import json, pathlib, subprocess, sys, tempfile

binary,scratch=sys.argv[1:]

def cursor(segment,bytes): return dict(segment=segment,bytes=bytes)
def item(path,origin): return json.dumps(dict(version=1,hlc=f'1796305200000-000000-{origin}',operation='delete',path=path,base=None)).encode()+b'\n'

with tempfile.TemporaryDirectory(prefix='gap-proof-',dir=scratch) as root:
 store=pathlib.Path(root)
 start,middle,tail=[item(path,'g1-a') for path in ('before','a/🧬','after')]
 area=store/'v1'/'origins'/'g1-a'/'segments'
 area.mkdir(parents=True)
 (area/'000000000000.jsonl').write_bytes(start+middle+tail)
 to=cursor(0,len(start)+len(middle))
 rows=[dict(origin='g1-a',start=cursor(0,len(start)),to=to,head=cursor(0,len(start)+len(middle)+len(tail))),
       dict(origin='g1-missing',start=cursor(0,0),to=cursor(0,2),head=cursor(0,3))]
 def read():
  run=subprocess.run([binary,'--read-fleet','replica-gaps',str(store),'1796305200000'],input=json.dumps({'ranges':rows}).encode(),capture_output=True,timeout=8)
  frames=[json.loads(line) for line in run.stdout.splitlines()]
  assert run.returncode==0 and frames[-1]=={'type':'complete','complete':True},frames
  return frames
 frames=read()
 expected=next(json.loads(line) for line in (area/'000000000000.jsonl').read_bytes()[len(start):to['bytes']].splitlines())
 events=[event for frame in frames if frame.get('type')=='events' for event in frame['events']]
 assert events==[dict(path=expected['path'],end=to,ms=int(expected['hlc'][:13]))],frames
 assert {frame['origin']:frame['available'] for frame in frames if frame['type']=='window'}=={'g1-a':True,'g1-missing':False},frames
 (area/'000000000000.jsonl').write_bytes(start+middle+tail.replace(b'"version": 1',b'"version": 7'))
 assert not any(frame.get('available') for frame in read()),'a corrupt row inside the examined head must withhold the window'
 large=b''.join(item(f'bulk/{index:04}-'+'y'*300,'g1-a') for index in range(512))
 assert len(large)>131072 and large[131071:131072]!=b'\n'
 (area/'000000000000.jsonl').write_bytes(start+large+tail)
 rows[:]=[dict(origin='g1-a',start=cursor(0,len(start)),to=cursor(0,len(start)+len(large)),head=cursor(0,len(start)+len(large)+len(tail)))]
 frames=read()
 offset=len(start)
 oracle=[]
 for line in large.splitlines(keepends=True):
  offset+=len(line)
  record=json.loads(line)
  oracle.append(dict(path=record['path'],end=cursor(0,offset),ms=int(record['hlc'][:13])))
 assert [event for frame in frames if frame.get('type')=='events' for event in frame['events']]==oracle
 print(json.dumps({'windows':2,'beforeCursorIgnored':True,'afterCutIgnored':True,'corruptHeadRefused':True,'crossingBufferEvents':len(oracle)}))
