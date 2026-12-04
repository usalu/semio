import json,sys,hashlib,os
R='/Users/ueli/Documents/semio/'
S=sys.argv[1]
j=json.load(open(S+'/stage.json'))
print(j['id'],j.get('after'),len(j['bases']))
for p,b in j['bases'].items():
    lp=R+p
    live=hashlib.sha256(open(lp,'rb').read()).hexdigest() if os.path.exists(lp) else None
    tr=os.path.exists(S+'/tree/'+p)
    st='OK' if live==b else 'STALE'
    print(st,'tree' if tr else 'NOTREE',p[-90:], 'base=null' if b is None else '', 'livegone' if live is None else '')
