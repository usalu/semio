import hashlib
import json
import os
from pathlib import Path
import selectors
import subprocess
import sys
import tempfile
import time

binary, scratch = sys.argv[1:]
now = '1796305182382'

def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(data)

def clock(origin):
    return f'{now}-000000-{origin}'

def attestation(origin,cursors):
    return dict(version=1,originId=origin,groupId='test',platform='linux',wallMs=int(now),hlc=clock(origin),sync=True,code='a'*64,cursors=cursors,files=1,manifest='b'*64,head=None,indexTree=None,view=None,queue={'incoming':0})

with tempfile.TemporaryDirectory(prefix='replica-lag-',dir=scratch) as root:
    store=Path(root)
    def origin(origin):
        return store/'v1'/'origins'/origin
    def head(origin,segment,bytes,events):
        write(store/'v1'/'heads'/f'{origin}_{segment}_{bytes}_{events}_{clock(origin)}','')
    lines=[json.dumps(dict(version=1,hlc=clock('b'),operation='delete',path=path,base=None))+'\n' for path in ('before','x/日本語','one','unpublished')]
    from_bytes=len(lines[0].encode())
    through_bytes=sum(len(row.encode()) for row in lines[:3])
    write(origin('b')/'segments'/'000000000001.jsonl',''.join(lines))
    head('b',1,through_bytes,5000)
    head('b',1,from_bytes,10)
    write(origin('a')/'attest.json',json.dumps(attestation('a',{'b':{'segment':1,'bytes':from_bytes}})))
    write(origin('b')/'attest.json',json.dumps(attestation('b',{})))
    write(origin('bad')/'attest.json',json.dumps(attestation('wrong',{})))
    write(origin('unreadable')/'attest.json','broken')
    b=['--read-fleet','replica-lag',str(store),now]
    def read(*options):
        ran=subprocess.run([binary,*b,*options],capture_output=True,timeout=10)
        frames=[json.loads(line) for line in ran.stdout.splitlines()]
        assert ran.returncode==0 and frames and frames[-1]=={'type':'complete','complete':True},(ran.returncode,len(frames),frames[-1].get('type') if frames else None)
        return frames
    seen=read()
    expected=5000-(5000*from_bytes)//through_bytes
    assert seen[0]=={'type':'behind','rows':[{'origin':'a','events':expected},{'origin':'b','events':0}]},seen
    assert [path for frame in seen if frame['type']=='paths' for path in frame['paths']]==[json.loads(line)['path'] for line in lines[1:3]],seen
    def shared():
        rows=read('--attestations')
        assert rows[0]=={'type':'attestation-origins','origins':['a','b','bad','unreadable']},rows
        assert any(row=={'type':'attestations-complete','complete':True} for row in rows),rows
        docs={}
        for row in rows:
            if row['type']!='attestation':continue
            assert row['digest']==hashlib.sha256(row['document'].encode()).hexdigest()
            assert row['older'] is True
            document=json.loads(row['document'])
            assert document['manifest']=='b'*64 and document['guards'] is None
            assert document['originId']==row['origin']
            docs[row['origin']]=document
        assert set(docs)=={'a','b'}
        return docs
    first=shared()
    write(origin('a')/'attest.json',json.dumps(attestation('a',{'b':{'segment':1,'bytes':through_bytes}})))
    second=shared()
    assert first['a']['cursors']['b']['bytes']==from_bytes
    assert second['a']['cursors']['b']['bytes']==through_bytes
    assert first['b']==second['b']
    assert read()==[{'type':'behind','rows':[{'origin':'a','events':0},{'origin':'b','events':0}]},{'type':'complete','complete':True}]
    cuts={f'probe-{index}':{'segment':1,'bytes':through_bytes} for index in range(40)}
    cuts['b']={'segment':1,'bytes':through_bytes}
    for index in range(64):
        name=f'probe-{index}'
        write(origin(name)/'attest.json',json.dumps(attestation(name,cuts)))
    with subprocess.Popen([binary,*b,'--attestations'],stdout=subprocess.PIPE,stderr=subprocess.PIPE) as child:
        with selectors.DefaultSelector() as selector:
            selector.register(child.stdout,selectors.EVENT_READ)
            assert selector.select(10),'missing first attestation progress'
            assert json.loads(child.stdout.readline())['type']=='attestation-origins'
            start=time.monotonic()
            child.kill()
            assert child.wait(3) != 0
            cancel_ms=round((time.monotonic()-start)*1000)
    observed=read('--attestations')
    assert sum(row['type']=='attestation' for row in observed)==66
    current=dict(second['a'])
    published=json.dumps(current,indent=2,ensure_ascii=False)+'\n'
    current_path=origin('a')/'attest.json'
    write(current_path,published)
    duplicate=dict(current,originId='duplicate',hlc=clock('duplicate'))
    write(origin('duplicate')/'attest.json',json.dumps(duplicate).replace('"originId": "duplicate"','"originId": "duplicate", "originId": "duplicate"'))
    def published_frame(document):
        authentic=read('--attestations')
        frame=next(row for row in authentic if row.get('origin')=='a')
        assert frame['document']==document and frame['older'] is False,frame
        assert frame['digest']==hashlib.sha256(document.encode()).hexdigest()
        assert not any(row.get('origin')=='duplicate' for row in authentic),authentic
        return authentic
    published_frame(published)
    published_frame(published)
    witness=current_path.stat()
    replaced=published.replace('"files": 1','"files": 2')
    assert replaced!=published and len(replaced)==len(published)
    write(current_path,replaced)
    os.utime(current_path,ns=(witness.st_atime_ns,witness.st_mtime_ns))
    published_frame(replaced)
    invalid=replaced.encode().replace(b'"b": {',b'"\xff": {',1)
    assert invalid!=replaced.encode()
    current_path.write_bytes(invalid)
    assert not any(row.get('origin')=='a' for row in read('--attestations'))
    print(json.dumps({'behind':expected,'paths':2,'normalized':['a','b'],'updated':True,'exactDocumentDigests':True,'cancelMs':cancel_ms,'freshAfterCancel':66,'preservedPublishedBytes':True,'sameSizeRevisionObserved':True,'duplicateMembersRefused':True,'invalidUtf8Refused':True}))
