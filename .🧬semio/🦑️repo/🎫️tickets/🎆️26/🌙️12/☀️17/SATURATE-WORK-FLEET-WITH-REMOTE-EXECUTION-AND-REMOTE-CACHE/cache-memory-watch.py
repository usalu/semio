import json,os,subprocess,time,re
F='/Users/ueli/Documents/semio/.cache/b/p/m/fleet/cache-server/v1/memory-facts.json'
OUT=os.path.join(os.path.dirname(os.path.abspath(__file__)),'🗑️generated','cache-memory-watch.tsv')
KEYS=('index','digests','digestExtent','rowExtent','rowsParked','pathExtent','indexBytes','entryCap','pinned','adopted','fresh','superseded','slotted')
open(OUT,'a').write('time\tpid\tfootprint\theap\textra\trss\t'+'\t'.join(KEYS)+'\n')
while True:
    try:
        d=json.load(open(F))
        rows=[l.split(None,2) for l in subprocess.run(['ps','-axo','pid=,rss=,command='],capture_output=True,text=True).stdout.splitlines()]
        found=sorted((int(r[1]),r[0]) for r in rows if len(r)==3 and re.search(r'sidecar/.*\.ts cache$',r[2]))
        pid=found[-1][1] if found else '-'
        m=re.search(r'Physical footprint:\s+(\S+)',subprocess.run(['vmmap','--summary',pid],capture_output=True,text=True,timeout=120).stdout) if pid!='-' else None
        row=[time.strftime('%H:%M:%S'),pid,m.group(1) if m else '-',d.get('heapBytes'),d.get('extraBytes'),d.get('rss')]+[d['rows'].get(k) for k in KEYS]
        open(OUT,'a').write('\t'.join(map(str,row))+'\n')
    except Exception as e:
        open(OUT,'a').write(f'{time.strftime("%H:%M:%S")}\terror {e}\n')
    time.sleep(600)
