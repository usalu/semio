import json,glob,sys,re
root='/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation'
done=r'resolveuid|\.pdf|/download/pdf|hrcak'
n=0
for p in sorted(glob.glob(root+'/*/🌱️habitat/🔣️.json')):
    d=json.load(open(p))['habitat']; R={r['id']:r for r in d['references']}
    for o in d['observations']:
        n+=1
        u=R.get(o.get('reference'),{}).get('url','-')
        if re.search(done,u): continue
        print(p.split('/')[-3],o['station'][:6],o['stage'],o['from'],o['to'],u.replace('https://','').replace('www.','')[:100])
print(n)
