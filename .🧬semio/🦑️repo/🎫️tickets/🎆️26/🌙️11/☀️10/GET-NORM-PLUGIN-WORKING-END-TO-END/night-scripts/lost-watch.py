import glob,hashlib,json,os,time
os.chdir('/Users/ueli/Documents/semio')
seen=set(glob.glob('.cache/f/lost/*'))
hit=[]; t=None
while True:
    for d in set(glob.glob('.cache/f/lost/*'))-seen:
        try: m=json.load(open(d+'/.lost.json'))
        except Exception: continue
        seen.add(d)
        if not m['path'].endswith('Cargo.lock') and ('📕️norm' in m['path'] or 'GET-NORM' in m['path']): hit.append((d,m['origin'],m['path'])); t=t or time.time()
    if hit and time.time()-t>20:
        hit=[h for h in hit if not os.path.isfile(h[2]) or hashlib.sha256(open(h[2],'rb').read()).hexdigest()!=json.load(open(h[0]+'/.lost.json'))['sha256']]
        t=None
    if hit and t is None:
        print(time.strftime('%T'),len(hit),'norm files replaced by the sync'); [print(*h) for h in hit[:20]]; break
    time.sleep(5)
