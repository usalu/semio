"""🗂️ Lays what worker-readiness' lists (own-texts-record/<Mac>-named-by-live.tsv) say live names and lacks, one held stage for each Mac and place, through whole-new-files-stage.py --without-doubled. Passes over the places that rest and the data files that are joined elsewhere. Usage, from the checkout root: python3 -I left-behind-by-place.py <g1-mNN>..."""
import collections,json,os,subprocess,sys
T=os.path.dirname(os.path.abspath(__file__));S=os.path.expanduser('~/.local/share/semio/');REST=('💻️os/🔨️modules/🔌️plugin/','🖥️Board2dHost/','🏗️build/📸️snapshot/','🛑️pick-gate','👷️surface-pick-binding','🔌️plugins/🔋️energy/','🔌️plugins/🖍️draw/','🔌️plugins/🪺️nest/','🎫️tickets/','⚙️settings-and-dock-persistence/','🧩tessellation/')
joined=set(json.load(open(S+'double-data-1-joined-stage/stage.json',encoding='utf8'))['bases'])
def place(p):
    a=p.split('/');b=a[a.index('🔨️modules')+1:] if a[0].startswith('🧰️') else a[2:]
    while b[0]=='🔨️modules':b=b[1:]
    return ''.join(c for c in '-'.join([b[0]]+(['os'] if '💻️os' in p else [])) if c.isascii() and (c.isalnum() or c=='-')).strip('-').lower()
for mac in sys.argv[1:]:
    G=collections.defaultdict(list)
    for l in open(S+'own-texts-record/'+mac+'-named-by-live.tsv',encoding='utf8'):
        p=l.split('\t')[0]
        if '/' in p and not os.path.lexists(p) and p not in joined and not any(r in p for r in REST):G[place(p)].append(p)
    for g,ps in sorted(G.items()):
        n=f'left-behind-{g}-of-{mac[3:]}';r=subprocess.run(['python3','-I',T+'/whole-new-files-stage.py',n,mac,f"{mac}'s new files of {g} that live names",'--without-doubled',*ps],capture_output=True,text=True)
        print('##',n,len(ps),'asked |',(r.stderr.strip().split('\n')[-1][:200] if r.returncode else ''));print('\n'.join('   '+x[:360] for x in r.stdout.split('\n') if x and not x.startswith('   ')),flush=True)
