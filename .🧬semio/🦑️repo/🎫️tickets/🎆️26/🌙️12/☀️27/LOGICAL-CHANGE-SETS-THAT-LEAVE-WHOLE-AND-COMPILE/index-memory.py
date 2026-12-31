"""🧮️ What the journal index of the sync program would hold for the store's real journals, counted from every line and Rust's sizes (Row 64 bytes, String 24 plus its bytes, a vector starts with room for 4 rows and doubles, a hash table keeps at most 7 of 8 places in a power of two, allocations rounded to 16 bytes). Reads the journals only; an estimate, no measurement of a process.
Usage: python3 -I index-memory.py"""
import glob,json,os,time
S="/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl";r16=lambda n:(n+15)//16*16
def table(n,entry):
    c=1
    while c*7//8<n:c*=2
    return c*(entry+1)
paths={};shas=set();rows=puts=size=git=gitdel=0;hl=0;t=time.time();O=set();plen={}
for f in glob.glob(S):
    if "/._" in f:continue
    O.add(f.split("/")[-3]);size+=os.path.getsize(f)
    for l in open(f,encoding="utf8",errors="replace"):
        i=l.find('"path":"');j=l.find('"',i+8);p=l[i+8:j]
        if "\\" in p:
            try:p=json.loads(l)["path"]
            except ValueError:continue
        k=l.find('"sha256":"');s=l[k+10:k+26] if k>=0 else None;rows+=1;a=l.find('"hlc":"');hl+=r16(l.find('"',a+7)-a-7)
        if s and s[0] in "0123456789abcdef":puts+=1;shas.add(int(s,16))
        g=p.startswith(".git/");git+=g;gitdel+=g and '"delete"' in l
        paths[p]=paths.get(p,0)+1
M=2**20;keys=sum(r16(len(p.encode())) for p in paths);cap=lambda n:4 if n<=4 else 1<<(n-1).bit_length();vec=sum(cap(n)*64 for n in paths.values());ng=[(p,n) for p,n in paths.items() if not p.startswith(".git/")];rng=sum(n for _,n in ng)
A=table(len(paths),48)+keys+vec+hl+puts*64
print(time.strftime("%T"),len(O),"origins,",size//M,"MB,",rows,"rows,",puts,"puts,",len(paths),"paths,",len(shas),"different contents; below .git",git,"rows, of them",gitdel,"deletions |",round(time.time()-t),"s")
print("one table by path, as built anew in a pass today:",A//M,"MB")
print("  plus today's list of all contents as text (indexed_shas), when a pass asks:",(table(len(shas),24)+len(shas)*64)//M,"MB")
print("kept index as written now (table by path + contents as 16-byte keys):",(A+table(len(shas),16))//M,"MB at rest")
v2=len(shas)*8;print("dense: sorted 8-byte keys of contents:",v2//M,"MB;  rows by path as fixed records (path key 8, place in the journal 8):",rows*16//M,"MB; without .git:",rng*16//M,"MB")
print("paths outside .git:",len(ng),"rows",rng)
