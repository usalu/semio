"""🧩️ Names every Rust file that arrived on live in the last <hours> and declares a module or includes a text whose file is not there: one such gap stops its crate and all above it. Judges only modules whose place is certain (`#[path]`, or `mod x;` beside x.rs or x/mod.rs), code in comments and strings left out as far as one line shows it. Reads live and the journals. Exit 0 none, 1 some.
Usage: python3 -I module-gaps.py [hours=24]"""
import glob,json,os,re,sys,time
R="/Users/ueli/Documents/semio/";os.chdir(R);hours=float(sys.argv[1]) if len(sys.argv)>1 else 24;since=(time.time()-hours*3600)*1000;F={}
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if "/._" in f or os.path.getmtime(f)*1000<since:continue
    for l in open(f,encoding="utf8",errors="replace"):
        if '.rs"' not in l:continue
        try:r=json.loads(l)
        except ValueError:continue
        if r.get("path","").endswith(".rs") and int(r["hlc"][:13])>=since:F[r["path"]]=max(F.get(r["path"],("","")),(r["hlc"][:13],f.split("/")[-3]))
gaps=[];seen=0
for p,(at,who) in sorted(F.items()):
    if p.startswith(".🧬semio/") or "/.cache/" in p or not os.path.isfile(p):continue
    seen+=1;d=os.path.dirname(p);path=None;inline=0
    for n,l in enumerate(open(p,encoding="utf8",errors="replace"),1):
        l=re.sub(r'^(\s*)(?:#\[cfg\([^"\n]*?\)\]\s*)+(?=#\[path)',r"\1",l)
        x=re.match(r'\s*#\[path\s*=\s*"([^"]+)"\]\s*(.*)$',l)
        if x:path,l=x[1],x[2]+"\n"
        m=re.match(r"\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+(r#)?(\w+)\s*([;{])",l)
        if m and m[3]=="{":inline+=1
        if m and m[3]==";":
            if path is not None:
                if not inline and not os.path.isfile(os.path.join(d,path)):gaps.append((at,who,p,n,path))
            elif not inline and not any(os.path.isfile(os.path.join(d,*s)) for s in((m[2]+".rs",),(m[2],"mod.rs"),(os.path.basename(p)[:-3],m[2]+".rs"),(os.path.basename(p)[:-3],m[2],"mod.rs"))):gaps.append((at,who,p,n,"mod "+m[2]))
        if m or (l.strip() and not l.strip().startswith(("#","//"))):path=None
        if not l.lstrip().startswith("//"):
            for q in re.findall(r'include(?:_str|_bytes)?!\("([^"$]+)"\)',l):
                q=re.sub(r"\\u\{([0-9a-fA-F]+)\}",lambda k:chr(int(k[1],16)),q)
                if "🤖️generated" not in q and not os.path.isfile(os.path.join(d,q)):gaps.append((at,who,p,n,"include "+q))
print(time.strftime("%T"),seen,"Rust files of",hours,"h,",len(gaps),"gaps in",len({g[2] for g in gaps}))
for at,who,p,n,x in gaps:print(time.strftime("%d %H:%M",time.localtime(int(at)/1000)),who,"|",p[-130:]+":"+str(n),"|",x[-110:])
sys.exit(bool(gaps))
