"""🔎️ Whether workers run the text of a landed stage: the source files are there, and both the tools were renewed and the service that starts the jobs was started after the last of them arrived. One reading call per machine. The times say nothing about what the service does: on 29 December m16 fulfilled all of this and still published. Usage: python3 -I worker-has-stage.py <stage> <origin>..."""
import os as _os;_os.environ['SEMIO_REPO_SELF_REINSTALL']='off'  # a direct call of repo may start its own reinstall on the hub (29 December)
import base64,glob,hashlib,json,os,subprocess,sys,time
R='/Users/ueli/Documents/semio/';B='.🧬semio/🦑️repo/⚡️cache/implementation/';O='/Users/Shared/semio-store/v1/origins/';S='/Users/ueli/.local/share/semio/'+sys.argv[1];sha=lambda b:hashlib.sha256(b).hexdigest();T=lambda s:time.strftime('%T',time.localtime(s)) if s else '-'
want=[k for k in json.load(open(S+'/stage.json'))['bases'] if '🧪️tests' not in k];tools=[f[len(R):] for f in glob.glob(R+B+'*/current.json')];good=[]
hub={k:json.load(open(R+k))['digest'] for k in tools}
for o in sys.argv[2:]:
    t=subprocess.run(['repo','fleet','mesh','call',o,'read','--input='+json.dumps({'paths':want+tools},ensure_ascii=False),'--json','--language=en'],capture_output=True,text=True,errors='replace',cwd=R,timeout=300)
    if '{' not in t.stdout:print(o,'no answer, exit',t.returncode);continue
    r=json.loads(t.stdout[t.stdout.index('{'):]);r=(r.get('data') or r).get('result') or r;rows={x['path']:x for x in r.get('files') or r.get('rows') or []};get=lambda k:base64.b64decode(rows[k]['base64']) if rows.get(k,{}).get('base64') else None
    came=max((rows.get(k,{}).get('mtimeMs',0)/1000 for k in want),default=0);text=sum(get(k)==open(S+'/tree/'+k,'rb').read() for k in want);P={k:json.loads(get(k)) for k in tools if get(k)};same=sum(P[k]['digest']==hub[k] for k in P);last=min((P[k]['promotedAtMs']/1000 for k in P if 'f4f42a1b' not in k),default=0)
    c=json.load(open(O+o+'/sidecar-code.json'));a=c['roles']['agent'];v=json.load(open(O+o+'/serving.json'))['verdict']['reason'];ok=text==len(want) and last>came and a['startedMs']/1000>came;good+=[o]*ok
    print(o,'| stage texts',text,'of',len(want),'arrived',T(came),'| tools renewed',T(last),'(as on the hub now',same,'of',len(tools),') | job service started',T(a['startedMs']/1000),'| says',v,'|','text there, NO PROOF of protection' if ok else 'not yet')
print('has it:',' '.join(good) or 'none')
