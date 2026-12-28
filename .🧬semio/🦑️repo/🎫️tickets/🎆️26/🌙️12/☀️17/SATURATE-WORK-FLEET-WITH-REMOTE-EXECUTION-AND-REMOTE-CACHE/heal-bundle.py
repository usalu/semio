"""🩹️ Repeats: bundle check, then every unresolved relative import is fetched create-only, each by itself, from the named sender (`fetch-from-sender.py`), until the interface bundles, nothing new is found or eight rounds are over. Usage: heal-bundle.py <machine>"""
import os,re,sys,subprocess,time
from concurrent.futures import ThreadPoolExecutor
T=os.path.dirname(os.path.abspath(__file__));B=os.path.expanduser('~/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun');E='🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/';done=set()
for _ in range(8):
    o=subprocess.run(['nice',B,T+'/ui-bundle-check.ts'],capture_output=True,text=True,timeout=90);o=o.stdout+o.stderr
    if 'FAILS' not in o and ' bundles' not in o:print('THE CHECK ITSELF FAILED:\n'+o[-600:]);sys.exit(6)
    if 'FAILS' not in o and ' bundles' in o:print(time.strftime('%T'),'BUNDLES');sys.exit(0)
    want=[]
    for q,i in re.findall(r'Could not resolve: "(\.[^"]+)" <- (\S.*)',o):
        i=i.strip();i=i if os.path.exists(i) else E+i;p=os.path.normpath(os.path.join(os.path.dirname(i),q))
        if os.path.exists(i) and not os.path.exists(p) and p not in done:want.append(p);done.add(p)
    if not want:print(time.strftime('%T'),'NOT BY MISSING FILES:\n'+o[-900:]);sys.exit(3)
    with ThreadPoolExecutor(3) as x:R=list(x.map(lambda w:(w,subprocess.run(['python3','-I',T+'/fetch-from-sender.py',sys.argv[1],w],capture_output=True,text=True,timeout=400)),want))
    for w,r in R:print((r.stdout.strip() or r.stderr.strip())[-300:],flush=True)
    if all(r.returncode for _,r in R):sys.exit(4)
sys.exit(5)
