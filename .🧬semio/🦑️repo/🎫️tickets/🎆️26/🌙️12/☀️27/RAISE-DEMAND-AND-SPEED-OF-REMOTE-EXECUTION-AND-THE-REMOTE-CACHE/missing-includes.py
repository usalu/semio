"""🧩️ Finds Rust files that name a file which does not exist: `#[path = "…"] mod x;` and `include!`, `include_str!`, `include_bytes!` with a plain text. Read only. Names inside comments and inside inline modules (whose paths count from elsewhere) are reported apart as "unsure". Usage, from the root of a checkout or a source folder: python3 -I missing-includes.py [<folder below it>…]"""
import collections,os,re,subprocess,sys
roots=sys.argv[1:] or ["🧰️framework","✏️s","🌎️hub","🏢️semio-tech"];SKIP={".git",".cache","node_modules","target",".venv"};seen=0;sure=[];unsure=[]
P=re.compile(r'#\[path\s*=\s*"([^"]+)"\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*;');I=re.compile(r'\binclude(?:_str|_bytes)?!\s*\(\s*"([^"]+)"\s*,?\s*\)')
plain=lambda s:re.sub(r"\\u\{([0-9A-Fa-f]+)\}",lambda m:chr(int(m[1],16)),s)
def depth(text,at):
    line=text[text.rfind("\n",0,at)+1:at]
    return line[:1] in(" ","\t") 
for root in roots:
    for d,ds,fs in os.walk(root):
        ds[:]=[x for x in ds if x not in SKIP]
        for f in fs:
            if not f.endswith(".rs"):continue
            p=os.path.join(d,f);seen+=1
            try:t=open(p,encoding="utf8").read()
            except (OSError,UnicodeDecodeError):continue
            if "#[path" not in t and "include" not in t:continue
            for kind,rx in(("path",P),("include",I)):
                for m in rx.finditer(t):
                    name=plain(m[1])
                    if os.path.exists(os.path.join(d,name)):continue
                    line=t[t.rfind("\n",0,m.start())+1:m.start()];row=(p,t.count("\n",0,m.start())+1,name)
                    (unsure if "//" in line or kind=="path" and depth(t,m.start()) else sure).append(row)
print(seen,"files,",len(sure),"names without a file,",len(unsure),"unsure")
for head,rows in(("programs",[r for r in sure if "🧪️" not in r[0]]),("tests",[r for r in sure if "🧪️" in r[0]])):
    print(f"\n## {head}: {len(rows)}")
    for p,n,x in rows:print(f"- {p}:{n} -> {x}")
if unsure:print("unsure:",*[f"\n  {p[-90:]}:{n} -> {x[-70:]}" for p,n,x in unsure[:15]])
