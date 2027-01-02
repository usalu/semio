"""🧺️ Lays one held stage from a set of texts that belong together: a JSON object path -> file with the chosen text (null deletes). Holds the name first, takes live's present sums as bases, leaves out what is the same on live, refuses the paths deleted on 30 December and files over 1 MiB. Never touches live. Usage, from the checkout root: python3 -I lay-set.py <stage without -stage> <title> <set.json> [--anew]"""
import hashlib,json,os,shutil,subprocess,sys,time
D=os.path.dirname(os.path.abspath(__file__));name,title,sj=sys.argv[1:4];S=os.path.expanduser('~/.local/share/semio/')+name+'-stage/';F='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/held.py'
M=json.load(open(sj,encoding='utf8'));gone={x.strip() for x in open(D+'/deleted-on-30-december.txt',encoding='utf8')};h=lambda b:hashlib.sha256(b).hexdigest()
for p,s in M.items():
    if p in gone:sys.exit('deleted on purpose: '+p)
    if s and os.path.getsize(s)>(8<<20 if os.path.basename(p)=='Cargo.lock' and name.endswith(('-lock','-locks')) else 1<<20):sys.exit('over 1 MiB: '+p)
if os.path.exists(S):
    if '--anew' not in sys.argv:sys.exit('exists already: '+S)
    if 'live-is-whole' not in json.load(open(S+'stage.json',encoding='utf8')).get('laidBy',''):sys.exit('not mine: '+S)
    shutil.rmtree(S)
subprocess.run(['python3','-I',F,'--hold',name,'live-is-whole: waits for the yes of the coordinating session'],check=True)
bases={};dele=[];same=[]
for p,s in sorted(M.items()):
    live=open(p,'rb').read() if os.path.isfile(p) else None
    if s is None:
        if live is not None:dele.append(p);bases[p]=h(live)
        continue
    b=open(s,'rb').read()
    if b==live:same.append(p);continue
    os.makedirs(os.path.dirname(S+'tree/'+p),exist_ok=True);open(S+'tree/'+p,'wb').write(b);bases[p]=h(live) if live is not None else None
json.dump({'version':1,'id':name,'lane':'agent','laidBy':'live-is-whole, '+time.strftime('%d %B %Y, %H:%M'),'title':title,'after':[],'deletes':dele,'bases':bases},open(S+'stage.json','w'),ensure_ascii=False,indent=1)
print(len(bases),'files,',sum(v is None for v in bases.values()),'new,',len(dele),'deleted,',len(same),'same on live already')
