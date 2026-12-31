"""🧩️ Whether every object of the old git packs that the shared record names lies in the new pack of the hub: compares the index files object by object, the old ones read from the store by their content and checked against their checksum. Reads only."""
import hashlib,json,os,struct,sys
K='/private/tmp/claude-501/s/669917017048/scratchpad/packs-live.json';B='/Users/Shared/semio-store/v1/blobs/';NEW='/Users/ueli/Documents/semio/.git/objects/pack/pack-917a03c90c16a06938948ecf7364a2ce3fab13ad.idx'
def names(b):
    assert b[:8]==b'\xfftOc\x00\x00\x00\x02' and hashlib.sha1(b[:-20]).digest()==b[-20:],'index damaged'
    n=struct.unpack('>256I',b[8:1032])[255];return [b[1032+20*i:1052+20*i] for i in range(n)]
new=set(names(open(NEW,'rb').read()));print('new pack',len(new),'objects',flush=True);live=json.load(open(K));missing=set();gib=0;unknown=[]
for n in sorted(live,key=lambda n:-live[n]['bytes']):
    if not n.endswith('.pack') or '917a03' in n:continue
    i=live.get(n[:-5]+'.idx');f=i and B+i['sha256'][:2]+'/'+i['sha256']
    if not i or not os.path.exists(f):unknown.append((n[:20],round(live[n]['bytes']/2**20)));continue
    b=open(f,'rb').read();assert hashlib.sha256(b).hexdigest()==i['sha256'];o=names(b);m=[x for x in o if x not in new];missing|=set(m);gib+=live[n]['bytes']/2**30
    print(n[5:17],'%.3f GiB'%(live[n]['bytes']/2**30),len(o),'objects, not in the new pack:',len(m),flush=True)
print('compared %.2f GiB, objects not in the new pack: %d; without index in the store: %s'%(gib,len(missing),unknown))
json.dump(sorted(x.hex() for x in missing),open('/private/tmp/claude-501/s/669917017048/scratchpad/packs-missing.json','w'))
