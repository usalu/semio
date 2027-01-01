"""🧩️ For the module files live names and does not have (mods-without-file.py): which running Mac has each, which sum and since when; secures a copy of every text found and follows the modules those texts name themselves. Usage, from the checkout root: python3 -I who-has-the-absent.py <folder> [folder...]"""
import base64,importlib.util,json,os,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));s=importlib.util.spec_from_file_location('m',T+'/mods-without-file.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
S=os.path.expanduser('~/.local/share/semio/own-texts-secured/');need={q:p for f in sys.argv[1:] for q,p in m.absent(f)};seen=set();have={}
while need.keys()-seen:
    ask=sorted(need.keys()-seen);seen|=set(ask);more={}
    for mac in ('m01','m07','m10','m14','m15','m16','m18','m21'):
        for i in range(0,len(ask),20):
            try:rows=json.loads(subprocess.run(['repo','fleet','mesh','call','g1-'+mac,'read','--json','--language=en','--input='+json.dumps({'paths':ask[i:i+20]},ensure_ascii=False)],capture_output=True,text=True,timeout=45).stdout)['result']['rows']
            except Exception:print('g1-'+mac,'did not answer');continue
            for r in rows:
                if not r.get('sha256'):continue
                c=base64.b64decode(r['base64']);have.setdefault(r['path'],[]).append(f"g1-{mac} {r['sha256'][:8]} "+time.strftime('%d. %H:%M',time.localtime(r['mtimeMs']/1000)));h=S+'g1-'+mac+'/';os.makedirs(h,exist_ok=True)
                if not os.path.exists(h+r['sha256']):open(h+r['sha256'],'wb').write(c);open(h+r['sha256']+'.path','w').write(r['path']+'\n')
                for q in m.asks(r['path'],c.decode(errors='replace')) if r['path'].endswith('.rs') else ():
                    if not os.path.isfile(q):more[q]=r['path']
    need={**more,**need}
print(time.strftime('%T'),len(need),'named and absent,',sum(1 for q in need if q in have),'found')
for q in sorted(need):print(' ',q[-105:],'|',have.get(q,'NOBODY'))
