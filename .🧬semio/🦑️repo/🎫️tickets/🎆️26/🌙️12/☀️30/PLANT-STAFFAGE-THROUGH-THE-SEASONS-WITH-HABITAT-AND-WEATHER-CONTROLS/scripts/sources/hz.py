import json,glob
root='/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation'
for p in sorted(glob.glob(root+'/*/🌱️habitat/🔣️.json')):
    d=json.load(open(p))['habitat']; n=p.split('/')[-3]
    h=d['climate'].get('hardinessC')
    est=any('hardinessC' in e for e in d.get('estimates',[]))
    print("##",n,h,'EST' if est else '','|',d['species'])
    if not est:
        for r in d['references']: print('   ',r.get('url'),'|',r['citation'][:160])
