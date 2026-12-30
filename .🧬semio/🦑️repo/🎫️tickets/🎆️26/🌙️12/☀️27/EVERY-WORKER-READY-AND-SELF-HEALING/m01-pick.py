"""🧮️ Picks from the unfinished listing of m01 the files that can hold work nobody has: changed there after the copy of 28 December was read (or not in it) and different from live in size or time. Counts first; writes part listings for the comparing tool. Reads the hub only."""
import json,os,re,time,collections
S=os.path.expanduser('~/.local/share/semio/');R='/Users/ueli/Documents/semio/'
new=json.load(open(S+'m01-unpublished-rest-2026-12-28/walk-whole.json'));old=json.load(open(S+'m01-unpublished-rest-2026-12-27/walk-whole.json'))['files']
F=new['files'];print(len(F),'files,',len(new['dirs']),'folders left')
stop=time.mktime((2026,12,25,0,0,0,0,0,-1))*1000
A={};B={};c=collections.Counter()
for p,(s,w) in F.items():
    o=old.get(p)
    if o is not None and o[0]==s and abs(o[1]-w)<1: 
        try: l=os.stat(R+p)
        except OSError: continue
        if l.st_size==s and w>=stop and abs(l.st_mtime*1000-w)>=1: B[p]=[s,w]
        continue
    try:
        l=os.stat(R+p)
        if l.st_size==s and abs(l.st_mtime*1000-w)<1: c['as live']+=1;continue
        c['differs in size' if l.st_size!=s else 'same size, other time']+=1
    except OSError: c['not on live']+=1
    A[p]=[s,w]
print('A, new or changed since the copy:',len(A),round(sum(v[0] for v in A.values() if v[0]<=1048576)/1e6,1),'MB',dict(c));print('B, as in the copy, same size as live, never compared:',len(B),round(sum(v[0] for v in B.values() if v[0]<=1048576)/1e6,1),'MB')
t=collections.Counter('/'.join(p.split('/')[:3])[:70] for p in A);print(t.most_common(8))
for n,X in(('A',A),('B',B)): json.dump({"dirs":[],"files":X,"other":[],"errors":[],"left":{}},open(S+f'm01-part-{n}.json','w'),ensure_ascii=False)
