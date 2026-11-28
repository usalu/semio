import subprocess,re,collections,sys
out=subprocess.run(["ps","-axo","pid=,rss=,etime=,command="],capture_output=True,text=True).stdout
rows=[]
for l in out.splitlines():
    p=l.split(None,3)
    if len(p)<4: continue
    pid,rss,et,cmd=int(p[0]),int(p[1]),p[2],p[3]
    if 'bun' not in cmd.split()[0] and not cmd.startswith('repo '): continue
    if '/bun' not in cmd.split(' ')[0] and not cmd.startswith('repo'): continue
    rows.append((pid,rss/1024,et,cmd))
def cls(c):
    if c.startswith('repo mcp'): return 'repo mcp (launcher)'
    m=re.search(r'(🚰|sidecar)',c)
    for k,pat in [('sidecar-role',r'sidecar/\S*\.ts (agent|scheduler|cache|spool|graph|ready|pool)'),]:
        mm=re.search(pat,c)
        if mm: return 'sidecar '+mm.group(1)
    if 'sidecar-closure' in c: return 'sidecar closure copy'
    if 'repo service host' in c: return 'repo service host'
    if 'slice-pool' in c: return 'slice-pool worker'
    if 'journal' in c: return 'resident journal'
    if 'graph-server' in c or 'graph/' in c and 'runner' in c: return 'graph runner'
    if 'supervisor' in c: return 'replica supervisor'
    m=re.search(r'script\.ts repo (\w+)(?: (\w+))?',c)
    if m: return 'repo CLI '+m.group(1)
    if '--eval' in c: return 'bun --eval (CLI child)'
    if 'bun test' in c: return 'bun test'
    if 'unit-cache' in c: return 'unit-cache'
    if 'repo-watch' in c: return 'repo-watch'
    return 'other bun'
g=collections.defaultdict(list)
for r in rows: g[cls(r[3])].append(r)
tot=0
print(f"{'class':32}{'n':>3}{'sumMB':>8}{'maxMB':>8}")
for k,v in sorted(g.items(),key=lambda kv:-sum(x[1] for x in kv[1])):
    s=sum(x[1] for x in v);tot+=s
    print(f"{k:32}{len(v):>3}{s:8.0f}{max(x[1] for x in v):8.0f}")
print('total',round(tot),'MB over',len(rows),'procs')
