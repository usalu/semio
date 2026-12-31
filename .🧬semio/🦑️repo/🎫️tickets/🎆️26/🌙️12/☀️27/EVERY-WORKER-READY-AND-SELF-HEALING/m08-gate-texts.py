"""🧺️ Secures the texts of g1-m08's own memory gate on the hub (read verb of the mesh, ten paths a call, one call at a time): every text that is not there yet goes to ~/.local/share/semio/m08-memory-gate-texts-2026-12-31/<sum>, `history.tsv` notes time, sum and path of each look. Private keys are never written. Reads the Mac only. Usage: m08-gate-texts.py"""
import base64,hashlib,json,os,subprocess,time
R=os.path.expanduser('~/.local/share/semio/');O=R+'m08-memory-gate-texts-2026-12-31/';u=json.load(open(R+'unsent-by-path.json'))['paths'];P=sorted(p for p,v in u.items() for x in v if x['machine']=='g1-m08' and 'host-capacity' in p)
D=[O]+[R+d+'/' for d in('own-texts-secured/g1-m08','m08-waiting-texts','m08-set-aside-2026-12-31')];H={};H0={}
if os.path.exists(O+'history.tsv'):
    for l in open(O+'history.tsv'):
        a=l.rstrip('\n').split('\t');H0[a[2]]=a[1]
got=new=changed=0;bad=[]
for i in range(0,len(P),10):
    try:r=subprocess.run(['repo','fleet','mesh','call','g1-m08','read','--json','--input='+json.dumps({'paths':P[i:i+10]})],capture_output=True,text=True,timeout=150,env={**os.environ,'SEMIO_LANGUAGE':'en'});rows=json.JSONDecoder().raw_decode(r.stdout[r.stdout.find('{'):])[0]['result']['rows']
    except (ValueError,KeyError,subprocess.TimeoutExpired) as e:bad+=P[i:i+10];continue
    for x in rows:
        if 'base64' not in x:bad.append(x.get('path'));continue
        b=base64.b64decode(x['base64']);h=hashlib.sha256(b).hexdigest()
        if b'PRIVATE KEY-----' in b:bad.append('private key: '+x['path']);continue
        got+=1;H[x['path']]=h
        if H0.get(x['path'],h)!=h:changed+=1;print('changed since the last look:',x['path'][-90:],time.strftime('%d. %T',time.localtime(x['mtimeMs']/1000)))
        if not any(os.path.exists(d+h) for d in D):
            open(O+h,'wb').write(b);new+=1
with open(O+'history.tsv','a') as f:
    for p,h in H.items():f.write(f"{time.strftime('%d. %T')}\t{h}\t{p}\n")
print(time.strftime('%T'),'asked',len(P),'read',got,'newly secured',new,'changed since the last look',changed,'not read',len(bad),bad[:4])
