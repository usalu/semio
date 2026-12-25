"""🛰️ Compares the root manifest and the closure files of the over-limit crates on every reachable peer with this tree (read-only)."""
import base64,hashlib,json,re,subprocess,sys,concurrent.futures as f,pathlib,difflib
root=pathlib.Path(sys.argv[1]);ticket=pathlib.Path(sys.argv[2]);origins=sys.argv[3].split(',')
paths=['Cargo.toml']+sorted({m for m in re.findall(r'^   source \d+ \d+ (.*)$',(ticket/'🗑️generated/files.txt').read_text(),re.M)})
def call(o,ps):
    out=subprocess.run(['repo','fleet','mesh','call',o,'read','--input=-'],input=json.dumps({'paths':ps}),capture_output=True,text=True,cwd=root,timeout=100).stdout
    return json.loads(out[out.index('\n{')+1 if '\n{' in out else out.index('{'):out.rindex('\n}')+2])
def one(o):
    todo,rows=paths,[]
    try:
        for _ in range(12):
            r=call(o,todo)
            if not r.get('ok'):return o,json.dumps(r)[:300],[]
            rows+=r['result']['rows'];todo=r['result'].get('rest') or []
            if not todo:break
    except Exception as e:return o,repr(e)[:300],rows
    return o,None if not todo else f'{len(todo)} unread',rows
with f.ThreadPoolExecutor(6) as ex:
    for o,err,rows in ex.map(one,origins):
        print('##',o,'read',len(rows),'of',len(paths),err or '')
        for r in rows:
            p=root/r['path'];mine=p.read_bytes() if p.exists() else b''
            if r.get('sha256')==hashlib.sha256(mine).hexdigest():continue
            print('  DIFF',r['path'],r.get('bytes'),'vs',len(mine))
            if r.get('base64'):
                for l in list(difflib.unified_diff(mine.decode().splitlines(),base64.b64decode(r['base64']).decode().splitlines(),lineterm='',n=0))[2:12]:print('     ',l[:220])
