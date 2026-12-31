#!/usr/bin/env python3
"""🔏️ Which folders of a standing test copy the source authorizer would refuse because they are links: for every own source file the `🧬️schema` folder beside it with all below, and the folder of every quoted relative `.json` path, whether the file exists or not (`runtimeDataDiscoveryV1` in 🛠️tools/🔏️authorizers/🟦️.ts); and every file the authorizer's lists declare (`RuntimeDataCompanions` of its schema, the graph roster), refused when it or a folder above it is a link (`readNxAuthorizerSourceV1`). Reads only. Usage: authorizer-sees-links.py <copy>; exit 0: none, 1: some."""
import collections,json,os,re,stat,sys
C=os.path.realpath(sys.argv[1])+"/";files=json.load(open(C[:-1]+".state.json",encoding="utf8"))["files"];JSONS=re.compile(r'(["\'`])(\.{1,2}/[^"\'`\\\r\n$]+\.json)\1');known={"":"real"}
def kind(d):
    """🧭️ real, link or absent, judged from the top as the authorizer does."""
    if d not in known:
        up=kind(os.path.dirname(d))
        if up!="real":known[d]=up
        else:
            try:known[d]="link" if stat.S_ISLNK(os.lstat(C+d).st_mode) else "real"
            except OSError:known[d]="absent"
    return known[d]
bad=collections.defaultdict(list);seen=set()
def schema(d):
    if d in seen:return
    seen.add(d);k=kind(d)
    if k=="link":bad[d].append("schema")
    elif k=="real" and os.path.isdir(C+d):
        for e in os.scandir(C+d):
            if e.is_symlink():bad[d+"/"+e.name].append("entry of a schema folder")
            elif e.is_dir():schema(d+"/"+e.name)
for r in files:
    if not re.search(r"\.[cm]?[jt]sx?$",r):continue
    h=os.path.dirname(r);schema((h+"/" if h else "")+"🧬️schema")
    try:text=open(C+r,encoding="utf8",errors="ignore").read()
    except OSError:continue
    for _,p in JSONS.findall(text):
        q=os.path.normpath(os.path.join(h,p))
        if q.startswith("..") or {"node_modules",".cache"}&set(q.split("/")):continue
        if kind(os.path.dirname(q))=="link":bad[os.path.dirname(q)].append(r)
LIBRARY="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
def listed(rel,read):
    try:return read(json.load(open(C+rel,encoding="utf8")))
    except OSError:return []
for p in listed(LIBRARY+"/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧬️schema/🔣️.json",lambda s:[p for row in s["$defs"]["RuntimeDataCompanions"]["const"] for p in row["paths"]])+listed(LIBRARY+"/🏗️build/🕸️graph/🔐️authority/📋️sources/🔣️.json",lambda s:[s["workspaceLibraryPath"]+"/"+n for n in [s["graphAuthority"]]+s["graphSelf"]+s["graphAdditional"]]):
    if kind(os.path.dirname(p))=="link":bad[os.path.dirname(p)].append("the authorizer's lists")
    elif os.path.islink(C+p):bad[p].append("the authorizer's lists")
print(len(files),"own files,",len(bad),"folders and files refused as links,",sum(v==["schema"] or "schema" in v for v in bad.values()),"of them schema folders")
for d,w in sorted(bad.items())[:8]:print("  ",d[-90:],"| named by",w[0][-80:])
sys.exit(1 if bad else 0)
