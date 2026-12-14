import re,glob,hashlib,os,subprocess
R='/Users/ueli/Documents/semio'
H='🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/'
f=glob.glob(R+'/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/REFIT*/🧾️refit-final.md')[0]
rows=re.findall(r'^\| `([a-z0-9-]+)` \| `([0-9a-f]{16})` \|',open(f).read(),re.M)
B='/Volumes/semio-store/v1/blobs'
def blob(d): 
    g=glob.glob(f'{B}/{d[:2]}/{d}*'); return g[0] if g else None
lostc={}
for p in glob.glob(R+'/.cache/f/lost/*/'+H+'*/🔣️.json'):
    k=p.split(H)[1].split('/')[0]
    h=hashlib.sha256(open(p,'rb').read()).hexdigest()
    lostc.setdefault(k,[]).append(h[:16])
for s,d in rows:
    p=R+'/'+H+s+'/🔣️.json'
    live=hashlib.sha256(open(p,'rb').read()).hexdigest() if os.path.exists(p) else ''
    hd=subprocess.run(['git','cat-file','blob','HEAD:'+H+s+'/🔣️.json'],cwd=R,capture_output=True).stdout
    h=hashlib.sha256(hd).hexdigest()
    print(s.ljust(34),'LIVE=PROVEN' if live[:16]==d else 'live!=proven', 'head=proven' if h[:16]==d else 'head!=proven', 'blob' if blob(d) else 'noblob', 'lost=proven' if d in lostc.get(s,[]) else '', live[:8],d[:8])
