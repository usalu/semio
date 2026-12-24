import json,subprocess,os,difflib,re
S='/private/tmp/claude-501/s/656240195805/scratchpad/lost'
ev=[json.loads(l) for l in open('.cache/f/conflicts/events.jsonl') if l.strip()]
r=[e for e in ev if e.get('atMs',0)>1798055000000 and e.get('event')=='conflict-detected']
for i in [1,2,3,4,5,6,7,9,12,13,14,15,16,17,18,19,21,22,23,24,25,26]:
    e=r[i]; b=e.get('base'); bf=f'{S}/{i:02d}.base.txt'; w=f'{S}/{i:02d}.win.txt'
    open(w,'wb').write(open(e['path'],'rb').read())
    if b and not os.path.exists(bf):
        subprocess.run(['repo','--language=en','replica','conflicts','--show',b,'--out',bf],capture_output=True)
    if not os.path.exists(bf): print(i,'NO BASE',str(b)[:10],e['path'][-80:]); continue
    m=subprocess.run(['diff3','-m',f'{S}/{i:02d}.txt',bf,w],capture_output=True)
    open(f'{S}/{i:02d}.merged.txt','wb').write(m.stdout)
    d=lambda x,y:sum(l[0] in '+-' and l[:3] not in('+++','---') for l in difflib.unified_diff(open(x,errors='replace').read().splitlines(),open(y,errors='replace').read().splitlines(),n=0,lineterm=''))
    print(i,'conflicts',m.stdout.decode(errors='replace').count('<<<<<<< '),'ours-vs-base',d(bf,f'{S}/{i:02d}.txt'),'theirs-vs-base',d(bf,w),e['path'][-85:])
