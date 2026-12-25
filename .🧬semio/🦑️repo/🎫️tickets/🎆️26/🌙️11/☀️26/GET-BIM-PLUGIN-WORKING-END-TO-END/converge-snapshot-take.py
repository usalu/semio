"""📸️ Frozen copy of the live tree by APFS clones, selected like the checkout snapshot protocol: take LIVE COPY take | renew <file>…"""
import ctypes,hashlib,json,os,stat,sys,time

live,copy,mode,*paths=sys.argv[1:]
protocol=json.load(open(os.path.join(live,'🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧬️schema/🔣️.json'),encoding='utf-8'))['definitions']['Protocol']['const']
libc=ctypes.CDLL(None,use_errno=True)
record=os.path.join(copy,'.taken.json')

def excluded(parts):
    name=parts[-1]
    if name in protocol['excludeEverywhere'] or (len(parts)==1 and name in protocol['excludeRootEntries']): return True
    for pattern in protocol['generatedOutputDirectories']:
        if len(parts)>=len(pattern) and all(p in ('*',q) for p,q in zip(pattern,parts[-len(pattern):])): return True
    return False

def walk():
    found,stack={},[()]
    while stack:
        parts=stack.pop()
        try: entries=list(os.scandir(os.path.join(live,*parts)))
        except FileNotFoundError: continue
        for entry in entries:
            child=parts+(entry.name,)
            if excluded(child): continue
            try: info=entry.stat(follow_symlinks=False)
            except FileNotFoundError: continue
            path='/'.join(child)
            if stat.S_ISLNK(info.st_mode): found[path]=('l',os.readlink(entry.path))
            elif entry.name in protocol['linkEverywhere'] and stat.S_ISDIR(info.st_mode): found[path]=('l',entry.path)
            elif stat.S_ISDIR(info.st_mode): stack.append(child)
            elif stat.S_ISREG(info.st_mode): found[path]=('f',info.st_size,info.st_mtime_ns)
    return found

def drop(path):
    try: os.remove(os.path.join(copy,path))
    except (FileNotFoundError,NotADirectoryError): pass

def put(path,row):
    target=os.path.join(copy,path)
    os.makedirs(os.path.dirname(target),exist_ok=True)
    drop(path)
    if row[0]=='l': os.symlink(row[1],target); return True
    if libc.clonefile(os.fsencode(os.path.join(live,path)),os.fsencode(target),0)==0: return True
    error=ctypes.get_errno()
    if error==2: return False
    raise OSError(error,os.strerror(error),path)

def row_of(root,path):
    try: info=os.lstat(os.path.join(root,path))
    except (FileNotFoundError,NotADirectoryError): return None
    if stat.S_ISLNK(info.st_mode): return ('l',os.readlink(os.path.join(root,path)))
    return ('f',info.st_size,info.st_mtime_ns)

def save(rows,info):
    info['digest']=hashlib.sha256(json.dumps(sorted(rows.items())).encode()).hexdigest()
    info['rows']=rows
    with open(record+'.new','w') as f: json.dump(info,f)
    os.replace(record+'.new',record)

if os.path.commonpath([os.path.realpath(copy),os.path.realpath(live)])==os.path.realpath(live): sys.exit('the copy must lie outside the repository')

if mode=='renew':
    info=json.load(open(record))
    rows={k:tuple(v) for k,v in info.pop('rows').items()}
    for name in paths:
        path=os.path.relpath(os.path.join(live,name),live)
        if path.startswith('..'): sys.exit('outside the repository: '+name)
        row=row_of(live,path)
        if row and row[0]=='f' and put(path,row):
            rows[path]=row_of(copy,path); print('renewed',path)
        elif row and row[0]=='l':
            put(path,row); rows[path]=row; print('relinked',path)
        elif row is None and path in rows:
            drop(path); del rows[path]; print('removed',path)
        else: sys.exit('neither a live file nor a copied one: '+name)
    info['renewed']=time.strftime('%F %T')
    save(rows,info)
    sys.exit()

if os.path.exists(copy) and not os.path.exists(record) and os.listdir(copy) and not os.path.exists(os.path.join(copy,'.taking')):
    sys.exit('refusing to write into a folder this script did not create: '+copy)
os.makedirs(copy,exist_ok=True)
open(os.path.join(copy,'.taking'),'w').close()
free=lambda: os.statvfs(copy).f_bavail*os.statvfs(copy).f_frsize
rows={}
if os.path.exists(record):
    rows={k:tuple(v) for k,v in json.load(open(record))['rows'].items()}
    os.remove(record)
started,before=time.time(),free()
for round in range(1,13):
    at=time.time()
    tree=walk()
    stale=[p for p,row in tree.items() if rows.get(p)!=row or (round==1 and row_of(copy,p)!=row)]
    gone=[p for p in rows if p not in tree]
    for path in gone: drop(path); del rows[path]
    for path in stale:
        if put(path,tree[path]): rows[path]=tree[path] if tree[path][0]=='l' else row_of(copy,path)
        else: rows.pop(path,None)
    print(f'[take] pass {round}: {len(tree)} entries, {len(stale)} copied, {len(gone)} removed, {time.time()-at:.0f} s',flush=True)
    if not stale and not gone: break
else:
    sys.exit('[take] the live tree never stayed unchanged for one pass; run take again')
wrong=[p for p,row in rows.items() if row_of(copy,p)!=row]
if wrong: sys.exit('[take] copy differs from its record: '+', '.join(wrong[:10]))
seconds,used=time.time()-started,before-free()
save(rows,{'taken':time.strftime('%F %T',time.localtime(at)),'seconds':int(seconds),'bytes':sum(r[1] for r in rows.values() if r[0]=='f'),'files':len(rows),'diskDelta':used})
os.remove(os.path.join(copy,'.taking'))
print(f"[take] {copy}: state of {time.strftime('%F %T',time.localtime(at))}, {len(rows)} entries, {seconds:.0f} s, free space fell by {used/2**20:.0f} MiB")
