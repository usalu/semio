"""🧹️ Lays one of my stages again without the files live already has in the very text of the stage (their author's sending came through by itself), and says which. Stops if live has a third text of any other file. Usage, from the checkout root: python3 -I drop-what-arrived.py <stage without -stage> <working folder>"""
import hashlib,json,os,shutil,subprocess,sys
D=os.path.dirname(os.path.abspath(__file__));n,A=sys.argv[1:3];S=os.path.expanduser('~/.local/share/semio/')+n+'-stage/';d=json.load(open(S+'stage.json',encoding='utf8'));h=lambda f:hashlib.sha256(open(f,'rb').read()).hexdigest() if os.path.isfile(f) else None
if 'live-is-whole' not in d.get('laidBy',''):sys.exit('not mine')
b=lambda x:x.get('sha256') if isinstance(x,dict) else x;gone=[p for p in d['bases'] if h(p)==h(S+'tree/'+p)];bad=[p for p,x in d['bases'].items() if p not in gone and h(p)!=b(x)]
if bad:sys.exit('live has a third text: '+' ; '.join(bad))
if not gone:print('nothing arrived');sys.exit()
T=os.path.join(A,'keep-'+n);shutil.rmtree(T,ignore_errors=True);os.makedirs(T);full={}
for i,p in enumerate(d['bases']):
    if p in gone:print('arrived by itself:',p[-110:]);continue
    f=S+'tree/'+p;g=os.path.join(T,str(i));full[p]=None
    if os.path.isfile(f):shutil.copyfile(f,g);full[p]=g
json.dump(full,open(os.path.join(T,'set.json'),'w',encoding='utf8'),ensure_ascii=False);sys.exit(subprocess.run([sys.executable,'-I',os.path.join(D,'lay-set.py'),n,d['title'],os.path.join(T,'set.json'),'--anew']).returncode)
