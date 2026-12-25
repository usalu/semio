import re,sys,urllib.request,urllib.parse,time
base="http://127.0.0.1:6320"
def get(p):
    try:
        with urllib.request.urlopen(base+urllib.parse.quote(p,safe="/:?=&%@.,-_~+!*'();$"),timeout=120) as r: return r.status,r.headers.get("content-type",""),r.read()
    except urllib.error.HTTPError as e: return e.code,"",e.read()
    except Exception as e: return 0,"",str(e).encode()
s,t,b=get("/"); print("/",s,t,len(b))
seen=set(); todo=[urllib.parse.unquote(x) for x in re.findall(r'src="([^"]+)"',b.decode())]
for m in re.findall(r'import[^"]*"([^"]+)"',b.decode()): todo.append(urllib.parse.unquote(m))
print(todo[:8])
extra=[]
bad=[];t0=time.time();count=0
while todo and time.time()-t0<float(sys.argv[1]):
    p=todo.pop()
    if p in seen or not p.startswith("/"): continue
    seen.add(p); s,t,b=get(p); count+=1
    if s!=200: bad.append((s,p[-200:],b[:600].decode("utf8","replace"))); continue
    if "javascript" in t:
        code=b.decode("utf8","replace")
        for m in re.findall(r'(?:\bfrom\s*|\bimport\s*\(\s*|\bimport\s+|new URL\(\s*)"(/[^"]+)"',code):
            todo.append(urllib.parse.unquote(m))
print("fetched",count,"pending",len(todo),"bad",len(bad),"secs",int(time.time()-t0))
for x in bad[:8]: print(x)
