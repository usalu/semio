"""🧾️ One checksum per stage: SHA-256 over the sorted lines `<sha256 of the file> <path>` of its tree, deletions as `deleted <path>`. A file that lies in the tree and is not listed in `bases` (a new one with `null`), or is listed and not there, is named and the stage gets no sum (exit 1). Usage: python3 -I stage-sum.py <stage>... | --look <stage>... (only names what is wrong)"""
import hashlib,json,os,sys
look=sys.argv[1:2]==["--look"];worst=0
for s in sys.argv[2 if look else 1:]:
    S=os.path.expanduser('~/.local/share/semio/')+s+'/';d=json.load(open(S+'stage.json'));gone=set(d.get('deletes') or []);listed=set(d['bases'])
    tree={os.path.relpath(os.path.join(a,f),S+'tree') for a,_,fs in os.walk(S+'tree') for f in fs if not f.startswith('._')};extra=sorted(tree-listed);lost=sorted(listed-gone-tree)
    if extra or lost:
        worst=1;print('NO SUM',s,f'{len(extra)} not listed, {len(lost)} missing',*(x[-70:] for x in (extra+lost)[:4]),sep=' | ');continue
    if look:continue
    rows=sorted(('deleted ' if p in gone else hashlib.sha256(open(S+'tree/'+p,'rb').read()).hexdigest()+' ')+p for p in listed|gone)
    print(hashlib.sha256('\n'.join(rows).encode()).hexdigest(),len(rows),s)
sys.exit(worst)
