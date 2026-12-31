"""🔭️ The disk census a worker's mesh program answered with `status`, largest first. Reads saved answers only. Usage: disk-census.py <file>... [--rows=<n>]"""
import json,sys
n=int(next((a[7:] for a in sys.argv if a.startswith('--rows=')),30));G=2**30
for p in [a for a in sys.argv[1:] if not a.startswith('--')]:
    t=open(p).read();i=t.find('\n{') if not t.startswith('{') else -1
    try:r=json.JSONDecoder().raw_decode(t[i+1:])[0]['result']
    except(ValueError,KeyError):print('==',p,'no answer');continue
    print('==',p,'free',round(r['diskFreeBytes']/G,1),'keys',list(r))
    found=[]
    def walk(o,path=''):
        if isinstance(o,dict):
            b=o.get('allocatedBytes',o.get('bytes'))
            if isinstance(b,(int,float)) and b>4e8:found.append((b/G,path,{k:v for k,v in o.items() if not isinstance(v,(dict,list)) and k not in('bytes','allocatedBytes')}))
            for k,v in o.items():walk(v,path+'/'+k)
        elif isinstance(o,list):
            for k,v in enumerate(o):walk(v,f'{path}[{k}]')
    walk(r)
    for b,q,x in sorted(found,key=lambda v:-v[0])[:n]:print(f'{b:7.2f}',q[-60:],json.dumps(x,ensure_ascii=False)[:230])
