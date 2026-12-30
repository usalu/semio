"""🗃️ Applies or records a merged file and verifies it later. / Wendet eine zusammengeführte Datei an, merkt sie und prüft sie später.

keep-merge.py apply <live> <content>   keep-merge.py record <live>…   keep-merge.py verify
"""
import hashlib,json,os,shutil,sys
root=os.path.dirname(os.path.abspath(__file__))
after,before=(os.path.join(root,'🗑️generated',n) for n in ('merge-after','merge-before'))
index=os.path.join(after,'binary-compile.json')
os.makedirs(after,exist_ok=True);os.makedirs(before,exist_ok=True)
rows=json.load(open(index)) if os.path.exists(index) else {}
def name(path): return 'bc-'+hashlib.sha256(path.encode()).hexdigest()[:12]+'-'+os.path.basename(path)
def record(path):
    shutil.copyfile(path,os.path.join(after,name(path)));rows[path]=name(path)
mode=sys.argv[1]
if mode=='apply':
    live,content=sys.argv[2:4]
    old=os.path.join(before,name(live))
    if os.path.exists(live) and not os.path.exists(old): shutil.copyfile(live,old)
    os.makedirs(os.path.dirname(live) or '.',exist_ok=True)
    shutil.copyfile(content,live);record(live);print('applied',live[-90:])
elif mode=='record':
    for live in sys.argv[2:]: record(live)
else:
    bad=[p for p,n in rows.items() if not os.path.exists(p) or open(p,'rb').read()!=open(os.path.join(after,n),'rb').read()]
    print(len(rows),'recorded;',len(bad),'differ');[print(p) for p in bad]
if mode!='verify': json.dump(rows,open(index,'w'),indent=1,ensure_ascii=False)
