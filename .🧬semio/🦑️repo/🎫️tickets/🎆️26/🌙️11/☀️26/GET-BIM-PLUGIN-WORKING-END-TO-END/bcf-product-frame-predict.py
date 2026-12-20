from pathlib import Path
import bisect,binascii,hashlib,io,json,struct,zipfile
T=Path(__file__).parent
p=Path('✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🚪️bcf/🏢️frame/issues.bcf')
L=[3,4,5,6,7,8,9,10,11,13,15,17,19,23,27,31,35,43,51,59,67,83,99,115,131,163,195,227,258]
LE=[0,0,0,0,0,0,0,0,1,1,1,1,2,2,2,2,3,3,3,3,4,4,4,4,5,5,5,5,0]
D=[1,2,3,4,5,7,9,13,17,25,33,49,65,97,129,193,257,385,513,769,1025,1537,2049,3073,4097,6145,8193,12289,16385,24577]
DE=[0,0,0,0,1,1,2,2,3,3,4,4,5,5,6,6,7,7,8,8,9,9,10,10,11,11,12,12,13,13]
ll=[8]*144+[9]*112+[7]*24+[8]*8
dl=[5]*32
def canonical(lengths):
 counts=[0]*16
 for n in lengths:
  if n:counts[n]+=1
 nxt=[0]*16;code=0
 for n in range(1,16):code=(code+counts[n-1])<<1;nxt[n]=code
 out=[]
 for n in lengths:
  out.append(nxt[n] if n else 0)
  if n:nxt[n]+=1
 return out
lc,dc=canonical(ll),canonical(dl)
class Bits:
 def __init__(self):self.out=bytearray();self.buf=0;self.n=0
 def write(self,v,n):
  self.buf|=(v&((1<<n)-1))<<self.n;self.n+=n
  while self.n>=8:self.out.append(self.buf&255);self.buf>>=8;self.n-=8
 def huff(self,code,n):
  for bit in range(n-1,-1,-1):self.write((code>>bit)&1,1)
 def end(self):
  if self.n:self.out.append(self.buf&255)
  return bytes(self.out)
def compress(raw):
 w=Bits();w.write(1,1);w.write(1,2);head=[-1]*(1<<15);prev=[-1]*len(raw);i=misses=skip=0
 def insert(pos):
  if pos+3<=len(raw):
   x=raw[pos]|raw[pos+1]<<8|raw[pos+2]<<16;key=((x*2654435761)&0xffffffff)>>17
   prev[pos]=head[key];head[key]=pos
 while i<len(raw):
  best=dist=0;skipping=skip>0
  if not skipping and i+3<=len(raw):
   x=raw[i]|raw[i+1]<<8|raw[i+2]<<16;key=((x*2654435761)&0xffffffff)>>17;c=head[key];chain=0
   while c!=-1 and chain<4:
    if i-c>32768:break
    limit=min(len(raw)-i,258);n=0
    while n<limit and raw[c+n]==raw[i+n]:n+=1
    if n>best:best,dist=n,i-c
    if best>=8:break
    c=prev[c];chain+=1
  if best>=3:
   j=bisect.bisect_right(L,best)-1;w.huff(lc[257+j],ll[257+j]);w.write(best-L[j],LE[j])
   j=bisect.bisect_right(D,dist)-1;w.huff(dc[j],dl[j]);w.write(dist-D[j],DE[j]);misses=skip=0
   end=i+best;inserted=i+1 if best>4 else end
   while i<end:
    if i<inserted:insert(i)
    i+=1
  else:
   w.huff(lc[raw[i]],ll[raw[i]]);misses+=1
   if skipping:skip-=1
   else:insert(i);skip=misses>>6
   i+=1
 w.huff(lc[256],ll[256]);return w.end()
def archive(entries):
 body=bytearray();central=bytearray()
 for name,data in entries:
  name=name.encode();c=compress(data);crc=binascii.crc32(data)&0xffffffff;offset=len(body)
  body+=struct.pack('<IHHHHHIIIHH',0x04034b50,20,2048,8,0,33,crc,len(c),len(data),len(name),0)+name+c
  central+=struct.pack('<IHHHHHHIIIHHHHHII',0x02014b50,20,20,2048,8,0,33,crc,len(c),len(data),len(name),0,0,0,0,0,offset)+name
 offset=len(body);body+=central;body+=struct.pack('<IHHHHIIH',0x06054b50,0,0,len(entries),len(entries),len(central),offset,0);return bytes(body)
raw=p.read_bytes()
with zipfile.ZipFile(io.BytesIO(raw)) as z:entries=[(n,z.read(n)) for n in z.namelist()]
base=archive(entries)
if base!=raw:raise RuntimeError(f'first-party archive preimage is not reproduced: {len(base)} vs {len(raw)}')
v=json.loads((T/'bcf-product-frame-vectors.json').read_text())['identities'];mapping={x['old'].encode():x['expected'].encode() for x in v}
updated=[]
for name,data in entries:
 if name.endswith('.bcfv'):
  for old,new in mapping.items():data=data.replace(old,new)
 updated.append((name,data))
result=archive(updated)
with zipfile.ZipFile(io.BytesIO(result)) as z:
 for name,data in updated:assert z.read(name)==data
out=T/'🗑️generated/frame-product-predicted.bcf';out.write_bytes(result)
print('baseline byte identical',hashlib.sha256(raw).hexdigest(),'predicted',hashlib.sha256(result).hexdigest(),'bytes',len(result))
