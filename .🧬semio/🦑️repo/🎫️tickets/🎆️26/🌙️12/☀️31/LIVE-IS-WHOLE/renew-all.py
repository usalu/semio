"""🔁️ Goes over my held stages: lays each again without the files live already has in the very same text (drop-what-arrived.py), keeps its record and its words for g1-m05, and names every stage whose base has moved to a third text. Stages that are wholly live are only named. Usage, from the checkout root: python3 -I renew-all.py <working folder> [stage without -stage]…"""
import glob,hashlib,json,os,subprocess,sys
D=os.path.dirname(os.path.abspath(__file__));F='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/';T=sys.argv[1];S=os.path.expanduser('~/.local/share/semio/');h=lambda f:hashlib.sha256(open(f,'rb').read()).hexdigest() if os.path.isfile(f) else None;b=lambda x:x.get('sha256') if isinstance(x,dict) else x
names=sys.argv[2:] or sorted(os.path.basename(os.path.dirname(f))[:-6] for f in glob.glob(S+'*-stage/stage.json') if 'live-is-whole' in str(json.load(open(f,encoding='utf8')).get('laidBy')))
for n in names:
    d=json.load(open(S+n+'-stage/stage.json',encoding='utf8'));t=S+n+'-stage/tree/';live=[p for p in d['bases'] if h(p)==h(t+p)];third=[p for p,x in d['bases'].items() if p not in live and h(p)!=b(x)]
    if len(live)==len(d['bases']):print('LIVE   ',n,len(live));continue
    if third:print('THIRD  ',n,[p[-70:] for p in third][:4]);continue
    if not live:continue
    r=subprocess.run([sys.executable,'-I',D+'/drop-what-arrived.py',n,T],capture_output=True,text=True)
    if r.returncode:print('FAILED ',n,(r.stdout+r.stderr)[-160:]);continue
    f=S+n+'-stage/stage.json';e=json.load(open(f,encoding='utf8'));R=d.get('readAndJoined')
    if isinstance(R,dict) and 'texts' in R:
        R['texts']=[x for x in R['texts'] if x['path'] in e['bases']]
        if R['texts']:e['readAndJoined']=R
    for k in('ownTextsReason','ownTextsAllowed'):
        if k in d:e[k]=d[k]
    json.dump(e,open(f,'w',encoding='utf8'),ensure_ascii=False,indent=1);print('RENEWED',n,len(d['bases']),'->',len(e['bases']),subprocess.run([sys.executable,'-I',F+'stage-sum.py',n+'-stage'],capture_output=True,text=True).stdout.split(' ')[0])
