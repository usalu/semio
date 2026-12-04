import json,sys,os
R='/Users/ueli/Documents/semio/'
S=sys.argv[1]
j=json.load(open(S+'/stage.json'))
for dp,dn,fn in os.walk(S+'/tree'):
    for f in fn:
        p=os.path.relpath(os.path.join(dp,f),S+'/tree')
        if p not in j['bases']: print('NOBASE-KEY', 'LIVE-EXISTS' if os.path.exists(R+p) else 'new', p[-100:])
print('deletes',j.get('deletes'))
