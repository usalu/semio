import re,os,sys,json,collections
ROOT="/Users/ueli/Documents/semio"
LIB=f"{ROOT}/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
SC=f"{LIB}/🏗️build/🌐️remote-execution/🛰️sidecar"
ROLES={"agent":"👷️agent","scheduler":"🗓️scheduler","cache":"🗄️cache","graph":"🕸️graph","pool":"🏊️pool","ready":"🚦️ready","spool":"📮️spool"}
IMP=re.compile(r'(?:from\s*|import\s*\(?\s*|import\s+)["\'](\.{1,2}/[^"\']+)["\']',re.S)
DYN=re.compile(r'import\(\s*["\'](\.{1,2}/[^"\']+)["\']\s*\)')
cache={}
def edges(p):
    if p in cache:return cache[p]
    try:s=open(p,encoding="utf8").read()
    except Exception:cache[p]=([],[]);return cache[p]
    if not re.search(r'\.(ts|tsx|mts|js|mjs)$',p):cache[p]=([],[]);return cache[p]
    dyn={m for m in DYN.findall(s)}
    allr={m for m in IMP.findall(s)}
    st=[x for x in allr if x not in dyn]
    cache[p]=(st,sorted(dyn));return cache[p]
def res(frm,sp):
    q=os.path.normpath(os.path.join(os.path.dirname(frm),sp))
    return q if os.path.exists(q) else None
def closure(role,dynamic=True):
    me=f"{SC}/🟦️.ts";ent=[me,f"{SC}/{ROLES[role]}/🟦️.ts"];seen={};stack=list(ent)
    while stack:
        p=stack.pop()
        if p in seen:continue
        seen[p]=1
        st,dy=edges(p)
        for sp in st:
            q=res(p,sp)
            if q:stack.append(q)
        if p!=me and dynamic:
            for sp in dy:
                q=res(p,sp)
                if q:stack.append(q)
    return set(seen)
def norm(n):
    if n.startswith("/"):return n
    return f"{LIB}/{n}"
EV=re.compile(r'^(\S+Z) (\w+) code changed, restarting \(deferred (\d+) s, ([^;]+); changed: (.*?)\) / ')
def events():
    out=[]
    for f in ["build-agent.log.1","build-agent.log","build-cache.log.1","build-cache.log","build-scheduler.log.1","build-scheduler.log"]:
        for line in open(f"{ROOT}/.cache/f/sidecars/{f}",encoding="utf8",errors="replace"):
            m=EV.match(line)
            if m:
                ch=[c.strip() for c in re.split(r',\s(?=/|[^\s,]*/)',m.group(5))]
                out.append((m.group(1),m.group(2),int(m.group(3)),m.group(4),ch))
    return out
if __name__=="__main__":
    ev=events();print(len(ev))
    for r in ("agent","scheduler","cache"):
        full=closure(r);stat=closure(r,False)
        print(r,"closure files",len(full),"static-only",len(stat))
