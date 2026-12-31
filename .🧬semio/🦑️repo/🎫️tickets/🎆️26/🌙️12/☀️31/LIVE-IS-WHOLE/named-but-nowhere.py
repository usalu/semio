"""🕳️ Modules and included files that the programs of a laid folder name and that are neither in the folder nor on live: with such a crate in the run, the compiler stops there. Holds only at the minute the folder is laid: a file that came to live later counts as there, although the folder lacks it. Reads only. Tests are counted apart. Usage, from the checkout root: python3 -I named-but-nowhere.py <folder below ~/.local/share/semio> ; ends with 1 when a program names one."""
import os,re,sys
F=os.path.expanduser("~/.local/share/semio/")+sys.argv[1];os.path.isdir("🧰️framework") and os.path.isdir(F) or sys.exit("start this from the checkout root, with a laid folder")
P=re.compile(r'(?m)^#\[path\s*=\s*"([^"]+)"\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*;');I=re.compile(r'\binclude(?:_str|_bytes)?!\s*\(\s*"([^"]+)"\s*,?\s*\)');G=re.compile(r'#\[cfg\((?:any\()?test\b');rows=[];n=0
for d,ds,fs in os.walk(F):
    ds[:]=[x for x in ds if x not in(".cache","target",".git","node_modules")]
    for f in fs:
        if not f.endswith(".rs"):continue
        p=os.path.join(d,f);n+=1;t=open(p,encoding="utf8",errors="replace").read();o=os.path.relpath(d,F)
        for k,rx in(("mod",P),("include",I)):
            for m in rx.finditer(t):
                x=re.sub(r"\\u\{([0-9A-Fa-f]+)\}",lambda c:chr(int(c[1],16)),m[1]);s=t.rfind("\n",0,m.start())+1
                if "//" in t[s:m.start()] or os.path.exists(os.path.join(d,x)) or os.path.exists(os.path.join(o,x)):continue
                before=t[max(0,s-60):s]+m[0];rows.append(("🧪️" in o+x or bool(G.search(before)),os.path.relpath(p,F),t.count("\n",0,m.start())+1,x))
own=[r for r in rows if not r[0]];print(n,"files read;",len(own),"names of programs without a file,",len(rows)-len(own),"of tests")
for _,p,l,x in own:print(f"NOWHERE {p}:{l} -> {x}")
sys.exit(1 if own else 0)
