"""🧩️ For a bundle of stages: which two share a file, whose base is not live's text, and how many tool files each holds. Reads only. Usage: python3 -I stage-overlap.py <stage>...   Exit 0: they can land side by side, 1: a shared file or a moved base, 2: a stage that cannot be read."""
import hashlib,itertools,json,os,subprocess,sys
S=os.path.expanduser('~/.local/share/semio/');R=os.path.abspath(__file__).split('/.🧬semio/')[0]+'/';bad=0;held={}
def sha(p):
    if not os.path.exists(p):return None
    with open(p,'rb') as f:return hashlib.sha256(f.read()).hexdigest()
for n in sys.argv[1:]:
    try:
        with open(S+n+'/stage.json',encoding='utf8') as f:d=json.load(f)
    except (OSError,ValueError) as e:print('CANNOT READ',n,e);sys.exit(2)
    held[n]={**{p:'delete' for p in d.get('deletes') or []},**{p:'write' for p in d['bases'] if p not in (d.get('deletes') or [])}}
    moved=[p for p,h in d['bases'].items() if sha(R+p)!=h];same=[p for p in moved if held[n][p]=='write' and sha(R+p)==sha(S+n+'/tree/'+p)]
    print(n,'|',len(held[n]),'files | bases not live:',len(moved),'(already live:',str(len(same))+')');[print('   moved',p[-110:]) for p in moved if p not in same];bad+=len(moved)>len(same)
for a,b in itertools.combinations(held,2):
    both=sorted(held[a].keys()&held[b].keys())
    if both:bad+=1;print('SHARED',a,'+',b,len(both));[print('   ',p[-110:]) for p in both]
print('stages',len(held),'|','nothing shared, all bases live' if not bad else 'LOOK ABOVE');sys.exit(1 if bad else 0)
