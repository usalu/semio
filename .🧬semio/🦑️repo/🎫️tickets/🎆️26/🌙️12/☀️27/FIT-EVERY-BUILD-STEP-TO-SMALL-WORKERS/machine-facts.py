"""🖥️ Prints what one machine published about itself in the shared store: free disk, free memory, and the disk images and lane volumes it names. Reads only. usage: machine-facts.py <origin>"""
import json,os,re,sys,time
D='/Users/Shared/semio-store/v1/origins/'+sys.argv[1]
def pick(x,p=''):
    if isinstance(x,dict):
        for k,v in x.items():
            if isinstance(v,(int,float)) and re.search(r'free|available|attached|images',k,re.I) and not isinstance(v,bool):print('  ',(p+'/'+k)[-90:],round(v/2**30,1) if v>1e8 else v)
            else:pick(v,p+'/'+k)
for f in sorted(os.listdir(D)):
    q=D+'/'+f
    if not f.endswith('.json') or os.path.getsize(q)>4e6:continue
    try:t=open(q).read();d=json.loads(t)
    except Exception:continue
    lanes=len(set(re.findall(r'/b/r/m/u/l/([a-z0-9-]+)',t)));vol=len(set(re.findall(r'disk\d+s1',t)))
    if lanes or vol or re.search(r'free|vailableMeg',t):
        print(f,time.strftime('%H:%M:%S',time.localtime(os.path.getmtime(q))),'lanes named',lanes,'volumes named',vol);pick(d)
