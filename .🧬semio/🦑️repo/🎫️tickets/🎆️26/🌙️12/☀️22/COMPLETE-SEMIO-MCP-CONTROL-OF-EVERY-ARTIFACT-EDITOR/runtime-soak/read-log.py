"""Lists the records of a folder event log with, per record, the edit ids its payload holds: read-log.py <events.semio> [edit id...]."""
import struct,sys,re
d=open(sys.argv[1],'rb').read(); at=0; rows=[]
while at+24<=len(d):
    assert d[at:at+8]==b'SEMIOEL1', at
    length=struct.unpack_from('<Q',d,at+8)[0]; payload=d[at+24:at+24+length]
    if len(payload)<length: break
    ids=sorted(set(re.findall(rb'edit-[0-9a-f]{16}',payload)))
    rows.append((at,length,payload[0],ids)); at+=24+length
print('records',len(rows),'bytes',len(d),'parsed',at)
for n,(at,length,kind,ids) in enumerate(rows):
    marks=' '.join(x for x in sys.argv[2:] if x.encode() in ids)
    print(n,'kind',kind,'len',length,'distinctEdits',len(ids),'n1' if b'n1' in d[at+24:at+64] else '',marks)
