"""usage: status.py STAGE [PARENT_STAGE...]: per file, base vs live vs parent tree sha"""
import json,hashlib,os,sys
R='/Users/ueli/Documents/semio/'
def sh(p):
    try:return hashlib.sha256(open(p,'rb').read()).hexdigest()
    except OSError:return None
st=sys.argv[1];par=sys.argv[2:]
s=json.load(open(st+'/stage.json'))
for p,b in s['bases'].items():
    live=sh(R+p);t=sh(st+'/tree/'+p)
    ps=[(q,sh(q+'/tree/'+p)) for q in par if os.path.exists(q+'/tree/'+p)]
    tag='base=live' if b==live else ('base=parent' if any(b==x for _,x in ps) else 'STALE')
    print(tag.ljust(12),('tree=base' if t==b else 'edited').ljust(9),'parent' if ps else '',p.split('🏗️build/')[-1][:90])
print('trees without base:',[p for p in os.popen('cd "%s/tree" && find . -type f'%st).read().split('\n') if p and p[2:] not in s['bases']])
print('deletes',s.get('deletes'))
