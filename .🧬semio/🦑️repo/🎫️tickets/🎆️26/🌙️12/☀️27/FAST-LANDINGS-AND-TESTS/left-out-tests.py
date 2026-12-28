"""✂️ Landings that applied (their log says "Landed N file(s)") and the tests their gates left out: over the limit of 24, or no affected test selected above 64. One log can hold several landings. Usage: python3 -I left-out-tests.py"""
import glob,os,re,time
R='/Users/ueli/Documents/semio/';T=R+'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/'
files=[os.path.join(d,f) for d,_,n in os.walk(T) for f in n if f.endswith(('.log','.out','.txt'))]+glob.glob(R+'.cache/f/runs/202612*/output.log')
book=open(R+'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/landings.md',encoding='utf8',errors='replace').read()
seen={}
for f in files:
    if os.path.getmtime(f)<time.mktime((2026,12,20,0,0,0,0,0,-1)): continue
    over=wide=declared=None;affected=None
    for i,l in enumerate(open(f,encoding='utf8',errors='replace'),1):
        if len(l)>3000: continue
        if l.startswith('Checking ') and 'staged base' in l: over=wide=affected=None
        m=re.search(r'(\d+) declared tests found, running the first (\d+)',l)
        if m: over=(int(m[1]),int(m[2]))
        m=re.search(r'too-wide.*?"count":(\d+)',l)
        if m and 'Affected tests not selected' in l: wide=int(m[1])
        m=re.search(r'^(\d+) tests? (?:selected|of)|(\d+) tests? selected from the changed files',l)
        if m: affected=int(m[1] or m[2])
        m=re.search(r'Landed (\d+) file\(s\).*rollback point (\S+)',l)
        if m:
            p=m[2].rstrip('.;,');seen[p]=(p,int(m[1]),over,wide,affected,f.replace(R,'').split('☀️')[-1][-70:]+':'+str(i));over=wide=affected=None
key=lambda r:re.search(r'(\d{8}T\d{6})',r[0])[1]
rows=sorted((r for r in seen.values() if key(r)>='20261219T230000'),key=key)
for p,n,over,wide,aff,src in rows: print(p[:60],'| files',n,'|',f'selected {over[0]}, ran {over[1]}, left out {over[0]-over[1]}' if over else 'none over 24','|',f'{wide} affected, none selected' if wide else '','|',aff if aff is not None else '','|',src)
ids=set(re.findall(r'landed by `repo land` \(id ([^)]+)\)',book));print(len(rows),'applied landings with a log;','left out over 24:',sum(1 for r in rows if r[2]),'; affected not selected:',sum(1 for r in rows if r[3]))
recent=re.findall(r'landed by `repo land` \(id ([^)]+)\)',book)[-48:];print('book entries without a log here:',[i for i in recent if not any(r[0].startswith(i) for r in rows)])
