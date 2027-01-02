"""🧳️ Lays what absent-of-sender.py found quiet on one Mac as held stages for the standing yes: one stage for each place, at most 60 files, named left-behind-<place>-of-<mac>. Asks all running Macs first and leaves out every file of which another one has a different text; those go into contested.json for reading. Usage, from the checkout root: python3 -I lay-left-behind.py <g1-mNN> <working folder>"""
import collections,json,os,re,subprocess,sys
D=os.path.dirname(os.path.abspath(__file__));F='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/';m,T=sys.argv[1:3];Q=json.load(open(T+'/quiet.json',encoding='utf8'));G=collections.defaultdict(dict);C={};word=lambda s:re.sub(r'[^a-z0-9-]','',s.lower()).strip('-') or 'x'
def place(p):
    q=p.split('/')
    if '🦑️repo' in p:return 'repo'
    if p.startswith('✏️s'):return word(q[2]) if len(q)>2 else 's'
    for k in('🧑‍🎨engine','♾️infinite','🔌️plugin','📡️spr','🧑‍💻dev'):
        if k in q:return {'🧑‍🎨engine':'renderer','♾️infinite':'infinite','🔌️plugin':'plugin','📡️spr':'channel','🧑‍💻dev':'dev'}[k]
    i=max([j for j,x in enumerate(q) if x=='🔨️modules'] or [-1]);return word(q[i+1]) if 0<=i<len(q)-1 else word(q[0])
for p,f in Q.items():
    if not os.path.isfile(p):G[place(p)][p]=f
def lay(n,S,anew):
    j=f'{T}/{n}.json';json.dump(S,open(j,'w',encoding='utf8'),ensure_ascii=False);return subprocess.run([sys.executable,'-I',D+'/lay-set.py',n,f'New files of {m} that its sent files on live name',j]+anew,capture_output=True,text=True)
for k,S in sorted(G.items()):
    for i in range(0,len(S),60):
        part=dict(list(S.items())[i:i+60]);n=f'left-behind-{k}-of-{m[3:]}-'+os.popen('date +%d-%H%M').read().strip()+('' if i==0 else f'-{i//60+1}');r=lay(n,part,[])
        if r.returncode:print('NOT LAID',n,(r.stdout+r.stderr).strip()[-120:]);continue
        o=subprocess.run([sys.executable,'-I',F+'own-texts.py',n+'-stage'],capture_output=True,text=True).stdout;bad={l.split(' | ')[-1] for l in o.split('\n') if l.startswith('OWN TEXT, NEVER')}
        if 'not answer' in o.lower():print('  some Mac did not answer for',n)
        if bad:
            C.update({p:part.pop(p) for p in list(part) if p in bad});S_=os.path.expanduser('~/.local/share/semio/')+n+'-stage'
            if part:lay(n,part,['--anew'])
            else:import_=__import__('shutil');import_.rmtree(S_);print(n,'all contested');continue
        print(subprocess.run([sys.executable,'-I',F+'stage-sum.py',n+'-stage'],capture_output=True,text=True).stdout.strip(),'| contested',len(bad))
json.dump(C,open(T+'/contested.json','w',encoding='utf8'),ensure_ascii=False);print(len(C),'contested')
