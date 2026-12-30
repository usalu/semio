"""🕸️ Whether files that moved on live during a run belong to what the tests load: follows every relative import, URL and quoted relative path from the test files, inside the repo. Usage: imports-touch.py <log of overlay-holds-stage.py> <stage> <test file>…   exit 0 none is reached, 1 some are"""
import os,re,sys
R='/Users/ueli/Documents/semio/';S=os.path.expanduser('~/.local/share/semio/')+sys.argv[2]+'/tree/';M={l.split('LIVE MOVED ')[1].strip() for l in open(sys.argv[1],errors='replace') if 'LIVE MOVED ' in l}
todo=list(sys.argv[3:]);seen=set(todo);miss=0
while todo:
    p=todo.pop();f=S+p if os.path.exists(S+p) else R+p
    if not p.endswith(('.ts','.tsx','.mjs','.js','.json')): continue
    try:t=open(f,encoding='utf-8').read()
    except (OSError,UnicodeDecodeError): miss+=1;continue
    for q in re.findall(r'''["'`](\.{1,2}/[^"'`\n$]{1,300})["'`]''',t) if not p.endswith('.json') else []:
        n=os.path.normpath(os.path.join(os.path.dirname(p),q.split('?')[0]))
        for c in(n,n+'.ts',n+'/🟦️.ts',n+'/index.ts'):
            if os.path.isfile(R+c) or os.path.isfile(S+c):
                if c not in seen: seen.add(c);todo.append(c)
                break
hit=sorted(M&seen);print(len(seen),'files reached,',miss,'not readable,',len(M),'moved,',len(hit),'of them reached');[print('  ',h) for h in hit];sys.exit(1 if hit else 0)
