import json, os, pathlib, struct, subprocess, sys, tempfile

binary,scratch,schema=sys.argv[1:]
ids=json.loads(pathlib.Path(schema).read_text())['definitions']['Policy']['const']['rates']['metrics']
ids_blob='\n'.join(ids).encode()
size=16+36*len(ids)
offset=(64+len(ids_blob)+7)&~7
width,buckets=60000,16
now=1796305200000
origin='g1-test'

def encode(values):
    start=now-len(values)*width
    data=bytearray(offset+buckets*size)
    struct.pack_into('<4sHHIIIIIIQQQQ',data,0,b'SMRG',1,2,width,buckets,len(ids),len(ids_blob),size,offset,0,now-width,now,0)
    data[64:64+len(ids_blob)]=ids_blob
    for n,value in enumerate(values):
        at=start+n*width
        row=offset+((at//width)%buckets)*size
        struct.pack_into('<QIdddd',data,row,at,1,value,value,value,value)
        struct.pack_into('<Q',data,row+size-8,at)
    return bytes(data)

with tempfile.TemporaryDirectory(prefix='rates-witness-',dir=scratch) as root:
    root=pathlib.Path(root)
    store=root/'source'
    ring=store/'v1'/'origins'/origin/'metrics'/'t2.ring'
    ring.parent.mkdir(parents=True)
    (root/'.cache'/'f').mkdir(parents=True)
    env={k:v for k,v in os.environ.items() if k!='SEMIO_MACHINE_STATE_DIRECTORY'}
    def read(at,expected,hit):
        call=subprocess.run([binary,'--read-fleet','rates',str(store),str(at)],input=str(root).encode(),capture_output=True,env=env,timeout=8)
        rows=[json.loads(line) for line in call.stdout.splitlines()]
        assert call.returncode==0 and rows[-1]=={'type':'complete','complete':True}, rows
        assert rows[0]['origin']==origin and rows[0].get('reusedMinuteRing')==hit, rows
        assert (rows[0]['totals'] or {}).get(ids[0])==expected, rows
    ring.write_bytes(encode([2,4,8]))
    read(now,[14,14,14],False)
    read(now,[14,14,14],True)
    read(now-60000,[6,6,6],True)
    original=ring.stat()
    ring.write_bytes(encode([2,4,9]))
    os.utime(ring,ns=(original.st_atime_ns,original.st_mtime_ns))
    read(now,[15,15,15],False)
    read(now,[15,15,15],True)
    values=list(range(1,17))
    first=now-len(values)*width
    def oracle(stamps):
        return [sum(value for index,value in enumerate(values) if index in stamps and first+index*width>=now-seconds*1000) for seconds in (900,3600,86400)]
    data=bytearray(encode(values))
    struct.pack_into('<Q',data,40,now-3*width)
    ring.write_bytes(data)
    read(now,oracle(range(16)),False)
    read(now,oracle(range(16)),True)
    row=offset+(((now-width)//width)%buckets)*size
    struct.pack_into('<Q',data,row+size-8,0)
    struct.pack_into('<Q',data,40,now-width)
    ring.write_bytes(data)
    read(now,oracle(range(15)),False)
    read(now,oracle(range(15)),True)
    ring.unlink()
    read(now,None,False)
    print(json.dumps({'unchangedReuses':5,'fullRingLaggingAndTornHead':True,'inPlaceEdit':15,'deleted':True,'backwardsWindow':6}))
