"""🌱️ Prepares a listing that asks for all known folder names at once instead of walking down the tree. Usage: seed-listing.py <folder of the new listing> <finished listing>…"""
import json,os,sys
S=os.path.expanduser('~/.local/share/semio/');A=S+sys.argv[1]+'/';os.makedirs(A,exist_ok=True);d=set()
for w in sys.argv[2:]:
    s=json.load(open(S+w+'/walk-whole.json'));d|=set(s['dirs'])
    for p in s['files']:
        while '/' in p:
            p=p.rsplit('/',1)[0]
            if p in d: break
            d.add(p)
d.discard('');first=lambda x:(0 if x.startswith(('🧰️','✏️','🌎️')) else 1 if '🎆️26/🌙️12' in x else 2,x)
if os.path.exists(A+'walk-whole.json'): raise SystemExit('exists already')
json.dump({"dirs":['']+sorted((x for x in d if '\ufffd' not in x),key=first),"files":{},"other":[],"errors":[],"left":{},"seeded":True},open(A+'walk-whole.json','w'),ensure_ascii=False);print(len(d),'folders')
