"""🚑️ One command for a broken interface: finds each unresolved import, the machine that sent its importer and has the file (`find-sender.py`), and fetches from it (`heal-bundle.py`), for up to three senders in turn. Creates only, never overwrites. Usage: heal-now.py"""
import os,re,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));B=os.path.expanduser('~/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun');E='🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/'
for turn in range(3):
    r=subprocess.run(['nice',B,T+'/ui-bundle-check.ts'],capture_output=True,text=True,timeout=90);o=r.stdout+r.stderr
    if 'FAILS' not in o and ' bundles' not in o:print('THE CHECK ITSELF FAILED:\n'+o[-600:]);sys.exit(6)
    if 'FAILS' not in o and ' bundles' in o:print(time.strftime('%T'),'BUNDLES');sys.exit(0)
    pairs=[]
    for q,i in re.findall(r'Could not resolve: "(\.[^"]+)" <- (\S.*)',o):
        i=i.strip();i=i if os.path.exists(i) else E+i;p=os.path.normpath(os.path.join(os.path.dirname(i),q))
        if os.path.exists(i) and not os.path.exists(p):pairs.append((i,p))
    if not pairs:print(time.strftime('%T'),'NOT BY MISSING FILES (changed second half?):\n'+o[-700:]);sys.exit(3)
    i,p=pairs[0];s=subprocess.run(['python3','-I',T+'/find-sender.py',i,p],capture_output=True,text=True,timeout=230).stdout;H=[l for l in s.split('\n') if 'HAS IT' in l];best=[l for l in H if 'importer = live' in l] or H
    kinds={l.split('HAS IT ')[1].split()[0] for l in H};print(time.strftime('%T'),p[-70:],'| has it:',[l.split()[0] for l in H],'versions',len(kinds),flush=True)
    if not best:print(s);sys.exit(4)
    h=subprocess.run(['python3','-I',T+'/heal-bundle.py',best[0].split()[0]],capture_output=True,text=True,timeout=560);print('from',best[0].split()[0],(h.stdout+h.stderr)[-600:].strip(),flush=True)
    if h.returncode==0:sys.exit(0)
sys.exit(5)
