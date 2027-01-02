"""🧱️ Cuts doubled-data-list.tsv into held stages for fast-landings' narrow exception: one place a stage, at most eight replaced texts each, every sum read anew from the Macs right now. A file whose texts are no longer those of the list stays out and is named. The stages that replace least on the Mac with the most come first. `lay` writes them, held, without the exception, and doubled-data-sums.tsv (stage, sum, files, replaced texts); `yes` enters the exception afterwards, which changes no sum, and refuses if a tree is no longer the one of the sums file. Usage, from the checkout root: python3 -I doubled-data-stages.py plan | lay | yes "<whose yes, time, its words>" <its time as YYYY-MM-DDTHH:MM>"""
import collections,hashlib,json,os,shutil,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));sys.path.insert(0,T);import ask_mac
S=os.path.expanduser('~/.local/share/semio/');MOST=8;TOLD='4360, 16:33';F='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/'
L=[l.rstrip('\n').split('\t') for l in open(T+'/doubled-data-list.tsv',encoding='utf8')];lay=sys.argv[1]=='lay';SUMS=T+'/doubled-data-sums.tsv'
def total(n):
    r=subprocess.run(['python3','-I',F+'stage-sum.py',n+'-stage'],capture_output=True,text=True)
    if r.returncode:sys.exit('NO SUM for '+n+': '+(r.stdout+r.stderr)[-200:])
    return r.stdout.split()[0]
if sys.argv[1]=='yes':
    want={r[0]:r for r in L}
    for l in open(SUMS,encoding='utf8'):
        n,h,*_=l.rstrip('\n').split('\t');J=S+n+'-stage/stage.json'
        if not os.path.isfile(J):print(n,'is gone (landed or removed)');continue
        if total(n)!=h:sys.exit('STOPS: '+n+' has another sum than the list that was agreed')
        d=json.load(open(J));d['replacesOwnNewTexts']={'whose':sys.argv[2],'atMs':int(time.mktime(time.strptime(sys.argv[3],'%Y-%m-%dT%H:%M'))*1000),'reason':'missing test data in several texts: live gets the one of the person who sent the test that reads it','texts':[{'machine':x.split(' ')[0],'path':p,'sha256':x.split(' ')[1],'told':TOLD} for p in d['bases'] for x in want[p][4:]]}
        assert 0<len(d['replacesOwnNewTexts']['texts'])<=MOST;json.dump(d,open(J,'w'),ensure_ascii=False,indent=1);print(n,h[:8],len(d['replacesOwnNewTexts']['texts']),'texts named')
    sys.exit()
GONE=set(open(T+'/deleted-on-30-december.txt',encoding='utf8').read().splitlines());assert len(GONE)==238
ask=collections.defaultdict(list);want={}
for r in L:
    p,w,s,place,*o=r;want[p]=(w,s,place,dict(x.split(' ') for x in o));ask[w].append(p);[ask[m].append(p) for m in want[p][3]]
G={m:ask_mac.read(m,ps) for m,ps in ask.items()};out=[];ok=[]
for p,(w,s,place,o) in want.items():
    bad=[m for m,h in [(w,s),*o.items()] if not G[m][p] or G[m][p]['sha256']!=h]
    (out if bad or os.path.lexists(p) or p in GONE else ok).append((p,bad or (['deleted in git on 30 December'] if p in GONE else ['live has it'])))
B=[];most=collections.Counter(m for p,_ in ok for m in want[p][3]).most_common(1)
for p,_ in sorted(ok,key=lambda q:(want[q[0]][2],q[0])):
    n=len(want[p][3]);g=want[p][2];b=next((b for b in B if b['place']==g and b['n']+n<=MOST),None)
    if not b:b={'place':g,'n':0,'p':[]};B.append(b)
    b['n']+=n;b['p'].append(p)
hit=lambda b:sum(most[0][0] in want[p][3] for p in b['p']) if most else 0;B.sort(key=lambda b:(hit(b),b['place']))
print(time.strftime('%T'),len(ok),'files,',sum(b['n'] for b in B),'replaced texts,',len(B),'stages; most on',most,'| no longer as in the list:',[(p[-60:],b) for p,b in out] or 'none');sums=[]
for i,b in enumerate(B,1):
    n=f'doubled-data-{i:02d}';print('  ',n,len(b['p']),'files',b['n'],'replaced,',hit(b),'of them there',b['place'][-60:])
    if not lay:continue
    h=subprocess.run(['python3','-I',F+'held.py','--hold',n,'laid by live-is-whole, waits for its GO and the last look of fast-landings'],capture_output=True,text=True)
    if h.returncode:sys.exit('NOT LAID, no hold: '+(h.stderr or h.stdout)[-200:])
    D=S+n+'-stage/';shutil.rmtree(D,ignore_errors=True)
    for p in b['p']:os.makedirs(os.path.dirname(D+'tree/'+p),exist_ok=True);open(D+'tree/'+p,'wb').write(G[want[p][0]][p]['data'])
    json.dump({'version':1,'id':n,'lane':'agent','laidBy':'live-is-whole, '+time.strftime('%d %B %Y, %H:%M'),'title':'Test data that live names, from the senders of its tests','after':[],'deletes':[],'bases':{p:None for p in b['p']}},open(D+'stage.json','w'),ensure_ascii=False,indent=1);sums.append([n,total(n),str(len(b['p'])),str(b['n'])])
if lay:open(SUMS,'w',encoding='utf8').write(''.join('\t'.join(r)+'\n' for r in sums));print(len(sums),'sums in doubled-data-sums.tsv')
