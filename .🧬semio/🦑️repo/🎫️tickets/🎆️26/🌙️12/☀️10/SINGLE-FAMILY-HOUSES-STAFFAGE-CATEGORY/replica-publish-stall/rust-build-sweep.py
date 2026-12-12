#!/usr/bin/env python3
"""🦀 Restore stale rust sources, Cargo.toml and build.rs under the framework: disk equals an older put and a newer authored put exists with no later delete."""
import sys,os,glob,hashlib,collections,importlib.util
apply='--apply' in sys.argv
sys.argv=['x','none']
d=os.path.dirname(os.path.abspath(__file__))
s=importlib.util.spec_from_file_location('s','%s/stale-revert-sentinel.py'%d);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
m.db.execute('pragma busy_timeout=300000')
held=m.held_paths();c=collections.Counter();P='🧰️framework/';TS=('🧰️framework/🛍️products/🦑️repo/','🧰️framework/🔨️modules/🏃️process/')
rows=collections.defaultdict(list)
for p,ms,seq,org,op,h in m.db.execute("select path,ms,seq,org,op,sha from ev where path like ? and (path like '%.rs' or path like '%Cargo.toml' or path like '%build.rs' or path like '%.ts' or path like '%.mjs') order by ms,seq",(P+'%',)):
    if p.endswith(('.ts','.mjs')) and not p.startswith(TS):continue
    rows[p].append((ms,seq,org,op,h))
for p,ev in rows.items():
    c['paths']+=1
    if ev[-1][3]!='put':c['newest-delete']+=1;continue
    f=m.R+p
    if not os.path.isfile(f):c['absent']+=1;continue
    cur=m.sha(f);first={}
    for ms,seq,org,op,h in ev:
        if op=='put' and h not in first:first[h]=(ms,org)
    if cur not in first:c['disk-not-in-history']+=1;continue
    cand=[(v[0],h) for h,v in first.items() if v[1] not in m.FOUR and not m.bad_target(v[0])]
    if not cand:continue
    cms,ch=max(cand)
    if ch==cur or cms<=first[cur][0]:c['current']+=1;continue
    if ev[-1][2]=='g1-m03' and ev[-1][4]==cur:c['newest-own-put']+=1;continue
    c['stale']+=1
    if m.own_skip(p,cur,ch):c['skip-own-bytes']+=1;continue
    if p in held:c['held']+=1;continue
    if m.recent(f):c['recent']+=1;continue
    b=glob.glob(m.V+'blobs/'+ch[:2]+'/'+ch)
    if not b:c['no-blob']+=1;continue
    data=open(b[0],'rb').read()
    if hashlib.sha256(data).hexdigest()!=ch:c['blob-mismatch']+=1;continue
    if not apply:c['would-restore']+=1;print(p[len(P):],first[cur][1],cur[:8],'->',first[ch][1],ch[:8]);continue
    mode=os.stat(f).st_mode&0o7777;t=f+'.restore-tmp';open(t,'wb').write(data);os.chmod(t,mode)
    if m.sha(f)!=cur:os.remove(t);c['changed-abort']+=1;continue
    os.replace(t,f)
    open(m.LOG,'a').write('| stale-behind | `%s` | disk %s (%s) older than put %s | - | - | %s | %s | %s | |\n'%(p,cur[:8],first[cur][1],ch[:8],ch[:8],first[ch][1],m.fmt(cms)))
    c['restored']+=1
print('rust-build:',' '.join('%s=%d'%kv for kv in sorted(c.items())))
