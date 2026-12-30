import json,glob,os,time,re
base='/Users/ueli/.claude/projects/-Users-ueli-Documents-semio'; state='/private/tmp/claude-501/s/630522798485/scratchpad/session-seen.json'
def ends():
    out={}
    for p in glob.glob(base+'/*.jsonl'):
        if '5aec7f45' in p or time.time()-os.path.getmtime(p)>6*3600: continue
        with open(p,'rb') as f:
            f.seek(max(0,os.path.getsize(p)-1500000)); data=f.read().split(b'\n')
        last=None
        for line in data:
            try: d=json.loads(line)
            except Exception: continue
            m=d.get('message') or {}
            if d.get('type')=='user' and not d.get('isSidechain'): last=None if last is None else last
            if d.get('type')=='assistant' and not d.get('isSidechain') and m.get('stop_reason')=='end_turn':
                t='\n'.join(b['text'] for b in m.get('content',[]) if b.get('type')=='text')
                if t.strip(): last=(d['timestamp'],t)
        if last:
            head=open(p,'rb').read(400000).decode('utf8','ignore'); n=re.findall(r'"(?:customTitle|title|agentName)":"([^"]+)"',head)
            out[os.path.basename(p)[:8]]=(n[0] if n else '?',last)
    return out
try: seen=json.load(open(state))
except Exception:
    seen={k:v[1][0] for k,v in ends().items()}; json.dump(seen,open(state,'w'))
while True:
    now=ends(); new={k:v for k,v in now.items() if v[1][0]>seen.get(k,'')}
    if new:
        time.sleep(20)
        for k,(n,(ts,t)) in new.items(): print('#####',n,ts[11:16],'UTC\n'+t[:3800],'\n'); seen[k]=ts
        json.dump(seen,open(state,'w')); break
    time.sleep(30)
