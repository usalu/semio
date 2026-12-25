import json,sys,re
for path in sys.argv[1:]:
    r=json.load(open(path))['result']
    print('=====',path)
    for f in r['files']:
        print('--',f['name'],f['bytes'],'age s',(f['ageMs'] or 0)//1000,'lines',len(f['tail']))
        seen={}
        for line in f['tail']:
            key=re.sub(r'\d+','#',line)[:90]
            seen[key]=(seen.get(key,(0,''))[0]+1,line)
        for n,line in list(seen.values())[-12:]:
            print(f'  {n}x {line[:420]}')
