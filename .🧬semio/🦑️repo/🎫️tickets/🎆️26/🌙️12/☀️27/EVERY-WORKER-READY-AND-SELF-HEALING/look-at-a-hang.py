"""🔬 Looks once, reading only, at a machine whose reports stand while its sync works: what the machine says of its sync and its mount, and in the same seconds what the hub's file server does. Usage: look-at-a-hang.py <origin> <out folder>"""
import json,os,re,subprocess,sys,time
from concurrent.futures import ThreadPoolExecutor
m,out=sys.argv[1],sys.argv[2];os.makedirs(out,exist_ok=True);os.environ['SEMIO_REPO_SELF_REINSTALL']='off';R='/Users/ueli/Documents/semio';S='/Users/Shared/semio-store/v1/'
def run(*a,t=60):
    try:return subprocess.run(a,capture_output=True,text=True,errors='replace',timeout=t,cwd=R).stdout
    except Exception as e:return type(e).__name__
def verb(v):
    o=run('repo','fleet','mesh','call',m,v,'--json','--language=en');i=o.find('{"ok"')
    try:return json.JSONDecoder().raw_decode(o[i:])[0]['result']
    except (ValueError,KeyError):return {'none':o[:200]}
def rpc():
    n=[int(x) for x in re.findall(r'\b\d+\b',run('nfsstat','-s'))];return n
def hub():
    a=rpc();t=time.time();time.sleep(5);b=rpc();return {'counters per second over 5 s (order of nfsstat -s)':[round((y-x)/(time.time()-t)) for x,y in zip(a,b)],'disk':run('iostat','-d','-c','2','-w','2','disk0').splitlines()[-1:],'nfsd':[l for l in run('ps','-axo','pid,state,time,%cpu,command').splitlines() if l.endswith('nfsd')],'load':os.getloadavg()}
def sockets():return [l for l in run('netstat','-an','-p','tcp').splitlines() if '.2049' in l]
def files():
    d=S+'origins/'+m+'/';n=time.time();r=[]
    for f in os.listdir(d):
        try:r.append((round(n-os.stat(d+f).st_mtime),f))
        except OSError:pass
    tmp=[(round(n-os.stat(S+'tmp/'+f).st_mtime),os.stat(S+'tmp/'+f).st_size,f) for f in os.listdir(S+'tmp') if f.startswith(m+'-')]
    return {'youngest files of its folder (seconds)':sorted(r)[:12],'its unfinished files in tmp (seconds, bytes)':sorted(tmp)[:12]}
at=time.strftime('%H%M%S')
with ThreadPoolExecutor(5) as p:
    w={k:p.submit(f) for k,f in {'status':lambda:verb('status'),'log':lambda:verb('log'),'hub':hub,'connections':sockets,'store':files}.items()};d={k:v.result() for k,v in w.items()}
json.dump(d,open(f'{out}/{m}-{at}.json','w'),ensure_ascii=False,indent=1)
b=(d['status'].get('boot') or {}).get('facts') or {};s=next((x for x in d['log'].get('files',[]) if x['name']=='service'),{})
print(time.strftime('%T'),m,'beat',b.get('beat'));print('its log',s.get('ageMs'),'ms old; store events:',[x[:19]+(' lost' if 'unreachable' in x else ' back') for x in s.get('tail',[]) if 'reachable' in x and '"en"' in x][-6:]);print('hub',d['hub']);print('store',d['store'])
ip=next((x['device'] for x in d['status'].get('mounts') or [] if x.get('type')=='nfs'),None);print('mount',ip,'| connections to the file server',len(d['connections']),'with waiting bytes',[l for l in d['connections'] if len(l.split())>2 and (l.split()[1]!='0' or l.split()[2]!='0')][:12])
