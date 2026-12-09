"""🔍 Finds imports removed versus HEAD whose names are still used in the live file."""
import sys,re,os,subprocess
diff=subprocess.run(["git","-c","core.quotepath=off","diff","HEAD","--unified=0","--","*.ts","*.mjs","*.mts","*.tsx"],capture_output=True,text=True,errors="ignore").stdout
cur=None;rem={};add={}
for l in diff.splitlines():
    if l.startswith("+++ "): cur=l[6:].strip() if l.startswith("+++ b/") else None
    elif l.startswith("-import ") and cur: rem.setdefault(cur,[]).append(l[1:].strip())
    elif l.startswith("+import ") and cur: add.setdefault(cur,[]).append(l[1:].strip())
hits=[]
for f,lines in rem.items():
    if not os.path.exists(f): continue
    src=open(f,encoding="utf-8",errors="ignore").read().splitlines()
    imps="\n".join(x for x in src if x.lstrip().startswith("import "))
    body="\n".join(x for x in src if not x.lstrip().startswith("import "))
    body=re.sub(r"`[^`]*`","",body,flags=re.S)
    for imp in lines:
        names=[]
        m=re.search(r"\{([^}]*)\}",imp)
        if m: names=[n.split(" as ")[-1].replace("type ","").strip() for n in m.group(1).split(",") if n.strip()]
        m2=re.match(r"import\s+(?:type\s+)?([A-Za-z_$][\w$]*)\s*(?:,|from)",imp)
        if m2: names.append(m2.group(1))
        m3=re.search(r"\*\s+as\s+([\w$]+)",imp)
        if m3: names.append(m3.group(1))
        for n in names:
            if n and not re.search(r"(?<![\w$])"+re.escape(n)+r"(?![\w$])",imps) and re.search(r"(?<![\w$.])"+re.escape(n)+r"(?![\w$:])",body):
                hits.append((f,n,imp))
print(len(rem),"files with removed imports;",len(hits),"suspect")
for f,n,i in hits: print(f"{n}\t{f}\t{i}")
