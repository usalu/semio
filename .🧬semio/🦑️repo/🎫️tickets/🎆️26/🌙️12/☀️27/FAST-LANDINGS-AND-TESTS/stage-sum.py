"""🧾️ One checksum per stage: SHA-256 over the sorted lines `<sha256 of the file> <path>` of its tree, deletions as `deleted <path>`. Usage: python3 -I stage-sum.py <stage>..."""
import hashlib,json,os,sys
for s in sys.argv[1:]:
    S=os.path.expanduser('~/.local/share/semio/')+s+'/';d=json.load(open(S+'stage.json'));rows=sorted(('deleted ' if p in (d.get('deletes') or []) else hashlib.sha256(open(S+'tree/'+p,'rb').read()).hexdigest()+' ')+p for p in d['bases'])
    print(hashlib.sha256('\n'.join(rows).encode()).hexdigest(),len(rows),s)
