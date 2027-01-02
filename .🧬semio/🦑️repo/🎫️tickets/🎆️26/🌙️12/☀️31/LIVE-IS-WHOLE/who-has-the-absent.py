"""🧩️ For the module files live names and does not have (mods-without-file.py): which running Mac has each, which sum and since when; secures a copy of every text found and follows the modules those texts name themselves. Usage, from the checkout root: python3 -I who-has-the-absent.py <folder> [folder...]"""
import importlib.util,os,sys,time
T=os.path.dirname(os.path.abspath(__file__));sys.path.insert(0,T);import ask_mac;s=importlib.util.spec_from_file_location('m',T+'/mods-without-file.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
S=os.path.expanduser('~/.local/share/semio/own-texts-secured/');need={q:p for f in sys.argv[1:] for q,p in m.absent(f)};seen=set();have={}
while need.keys()-seen:
    ask=sorted(need.keys()-seen);seen|=set(ask);more={}
    for mac in ('m01','m07','m10','m14','m15','m16','m18','m21'):
        for p,r in ask_mac.read('g1-'+mac,ask).items():
                if not r:continue
                c=r['data'];have.setdefault(p,[]).append(f"g1-{mac} {r['sha256'][:8]} "+time.strftime('%d. %H:%M',time.localtime(r['mtimeMs']/1000)));h=S+'g1-'+mac+'/';os.makedirs(h,exist_ok=True)
                if not os.path.exists(h+r['sha256']):open(h+r['sha256'],'wb').write(c);open(h+r['sha256']+'.path','w').write(p+'\n')
                for q in m.asks(p,c.decode(errors='replace')) if p.endswith('.rs') else ():
                    if not os.path.isfile(q):more[q]=p
    need={**more,**need}
print(time.strftime('%T'),len(need),'named and absent,',sum(1 for q in need if q in have),'found')
for q in sorted(need):print(' ',q[-105:],'|',have.get(q,'NOBODY'))
