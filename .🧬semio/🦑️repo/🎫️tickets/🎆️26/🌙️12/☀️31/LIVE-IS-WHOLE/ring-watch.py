"""🔔 Reads fast-landings' left-behind-rings.log on from where it stopped last (🗑️generated/ring-watch.pos), so that no ring is lost between two runs; ends 20 s after the first new line with one of the words, printing all new ones. `--night` leaves out the files that are only absent, which the morning's lists find by themselves. `--open` prints instead every ring so far whose file is still absent on live. Usage, from the checkout root: python3 -I ring-watch.py [hours, 10] | --open"""
import os,re,sys,time
L=os.path.expanduser('~/.local/share/semio/fast-landings/left-behind-rings.log');P=os.path.dirname(os.path.abspath(__file__))+'/🗑️generated/ring-watch.pos';W=re.compile('NAMED AND ABSENT|ABSENT MODULE|REFUSED BY ALL|STALE BASE|SHUTS A WORKSPACE|two in turn' if '--night' not in sys.argv or sys.argv.remove('--night') else 'REFUSED BY ALL|STALE BASE|SHUTS A WORKSPACE|two in turn')
if '--open' in sys.argv:
    seen=set()
    for l in open(L,encoding='utf8',errors='replace'):
        if W.search(l):
            for p in re.findall(r'(?:🧰️framework|✏️s|🌎️hub|🎓️teaching)/[^|\n]+?\.(?:rs|tsx|ts|json|mjs|toml)',l):
                if p not in seen and not os.path.exists(p) and 'REFUSED' not in l and 'STALE' not in l:seen.add(p);print(l[:22].strip(),'|',p[-120:])
    print(len(seen),'named in a ring and still absent');sys.exit()
pos=int(open(P).read()) if os.path.isfile(P) else os.path.getsize(L);open(P,'w').write(str(pos));end=time.time()+float((sys.argv[1:] or ['10'])[0])*3600
while time.time()<end:
    if os.path.getsize(L)<pos:pos=0
    if os.path.getsize(L)>pos:
        with open(L,'rb') as f:f.seek(pos);b=f.read()
        b=b[:b.rfind(b'\n')+1]
        if W.search(b.decode(errors='replace')):
            time.sleep(20)
            with open(L,'rb') as f:f.seek(pos);b=f.read()
            b=b[:b.rfind(b'\n')+1];pos+=len(b);open(P,'w').write(str(pos));print('\n'.join(x[:600] for x in b.decode(errors='replace').split('\n') if W.search(x)));sys.exit()
        pos+=len(b);open(P,'w').write(str(pos))
    time.sleep(10)
