import json,re,sys
d=json.load(sys.stdin)
def move(text,former,live):
    pattern=re.compile(r"(?<![\w.@+\-/])"+re.escape(former)+r"(?=[/\"\\\s,\]\}:]|$)")
    return pattern.sub(lambda _:live,text)
def row(r,formers,live):
    p=r["path"];f=r["fact"]
    for former in formers:
        if former==live or former.startswith(live+"/") or live.startswith(former+"/"):continue
        p=move(p,former,live)
        f=move(f,former,live) if isinstance(f,str) else f
    return {**r,"path":p,"fact":f}
print(json.dumps([row(r,d["formers"],d["live"]) for r in d["rows"]]))
