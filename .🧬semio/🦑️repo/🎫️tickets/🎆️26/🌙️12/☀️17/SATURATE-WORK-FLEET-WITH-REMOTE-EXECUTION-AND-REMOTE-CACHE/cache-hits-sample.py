#!/usr/bin/env python3
"""📏️ Samples the cache server's CPU time and the fleet's remote-cache counters; `cache-hits-sample.py <out.jsonl> [interval] [count]`."""
import json,subprocess,sys,time,re
out,interval,count=sys.argv[1],int(sys.argv[2]) if len(sys.argv)>2 else 300,int(sys.argv[3]) if len(sys.argv)>3 else 400
def seconds(text):
    parts=[float(p) for p in text.replace('-',':').split(':')]
    value=0
    for p in parts: value=value*60+p
    return value
def run(*command): return subprocess.run(command,capture_output=True,text=True,timeout=60).stdout
def find(o):
    if isinstance(o,dict):
        if 'fleet' in o and 'windowsSeconds' in o: return o
        for v in o.values():
            r=find(v)
            if r: return r
for _ in range(count):
    row={'at':int(time.time())}
    try:
        pid=run('lsof','-nP','-tiTCP:6094','-sTCP:LISTEN').split()
        row['pid']=int(pid[0]) if pid else None
        table=[l.split(None,4) for l in run('ps','-axo','pid=,ppid=,time=,rss=,command=').splitlines()]
        if pid:
            family=[r for r in table if r[0]==pid[0] or r[1]==pid[0]]
            row['cpu']={r[0]:seconds(r[2]) for r in family}
            row['rssMiB']=sum(int(r[3]) for r in family)//1024
        rates=find(json.loads(run('repo','fleet','status','--json','--section=rates')))
        row['rates']={k:v for k,v in rates['fleet'].items() if k.startswith('cache.remote')}
        row['load']=run('sysctl','-n','vm.loadavg').strip()
    except Exception as error: row['error']=str(error)[:200]
    with open(out,'a') as handle: handle.write(json.dumps(row)+'\n')
    time.sleep(interval)
