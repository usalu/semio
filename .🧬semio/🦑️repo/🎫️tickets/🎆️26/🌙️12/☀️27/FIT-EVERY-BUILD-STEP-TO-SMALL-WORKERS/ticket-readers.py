import re,os,sys
from concurrent.futures import ThreadPoolExecutor
R="/Users/ueli/Documents/semio/"; ext=(".ts",".tsx",".mts",".mjs",".rs",".go",".py",".json",".toml")
fs=[l.rstrip("\n") for l in open("index.txt",encoding="utf8")]
fs=[f for f in fs if f.startswith(tuple(sys.argv[1:])) and f.endswith(ext)]
pat=re.compile(r'🎫️tickets')
def rd(f):
    try:
        if os.path.getsize(R+f)>2_000_000: return
        s=open(R+f,encoding="utf8").read()
    except (OSError,UnicodeDecodeError): return
    if '🎫️tickets' in s: return f,[l.strip()[:260] for l in s.split("\n") if '🎫️tickets' in l][:4]
with ThreadPoolExecutor(6) as p: out=[r for r in p.map(rd,fs,chunksize=128) if r]
print(len(fs),"read",len(out),"hits")
test=[r for r in out if "🧪️tests" in r[0]]
print("in tests",len(test))
import json; json.dump(out,open("tickets-"+str(len(fs))+".json","w"),ensure_ascii=False)
