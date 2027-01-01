"""📏 Which crates the code of ONE finished component comes from, without numpy: matches every function of the finished file with the functions of the named rlibs, relocation fields zeroed (the reading parts are `wasm_size_attrib.py`'s). A body found in several crates counts for the first and is listed as shared. usage: python3 live-code-by-crate.py <folder of wasm_size_attrib.py> <finished.wasm> <folder of rlibs> <out.json>"""
import collections,glob,json,os,re,sys,types
fake=types.ModuleType("numpy");fake.array=lambda x,t=None:list(x);fake.uint32=fake.uint64=fake.int64=None;sys.modules["numpy"]=fake
sys.path.insert(0,sys.argv[1]);import wasm_size_attrib as A
wasm,folder,out=sys.argv[2:5];where=collections.defaultdict(lambda:collections.defaultdict(list));cand=collections.defaultdict(set);rl=sorted(glob.glob(folder+"/*.rlib"))
for n,p in enumerate(rl):
    crate,sz,b2,h,rid,fams,cd=A.scan_rlib(p);crate=re.sub(r"-0\.rlib$|^lib","",os.path.basename(p))
    for s,b,k,r in zip(sz,b2,h,rid):where[(s,b,k)][crate].append(fams[r])
    for k,v in cd.items():cand[k]|=v
    if n%30==0:print(n,len(rl),file=sys.stderr,flush=True)
live=collections.Counter();shared=collections.Counter();names=collections.Counter();total=matched=count=0;used=collections.Counter()
for body in A.final_funcs(wasm):
    s=len(body);total+=s;count+=1;b=body[0]*256+body[1] if s>1 else 0;hit=None
    for m in cand.get((s,b),()):
        if m and m[-1][0]+m[-1][1]>s:continue
        x=bytearray(body)
        for o,l in m:x[o:o+l]=bytes(l)
        k=(s,b,A.HASH(bytes(x)))
        if k in where:hit=k;break
    if hit is None:continue
    matched+=s;rows=[(c,f) for c in sorted(where[hit]) for f in where[hit][c]];i=used[hit];used[hit]+=1;c,f=rows[min(i,len(rows)-1)];live[c]+=s;names[(c,f)]+=s
    if len(where[hit])>1:shared[tuple(sorted(where[hit]))[:3]]+=s
json.dump({"total":total,"functions":count,"matched":matched,"live":live.most_common(),"shared":[[list(k),v] for k,v in shared.most_common(30)],"names":[[*k,v] for k,v in names.most_common(40000)]},open(out,"w"))
print("code",total/1e6,"MB in",count,"functions, matched",round(matched/1e6,1))
for c,v in live.most_common(30):print(round(v/1e6,2),c)
for k,v in shared.most_common(8):print("shared",round(v/1e6,2),k)
