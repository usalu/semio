"""copies shared norm files (outside the artifacts) that differ from live into the frozen tree and removes those live no longer has; Rust files only with --rs; --dry only lists"""
import os,sys,filecmp,shutil
L='/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm'; F=os.path.expanduser('~/norm-frozen/✏️s/🔌️plugins/📕️norm'); n=0; DRY='--dry' in sys.argv
ONLY=os.path.join(os.path.dirname(os.path.abspath(__file__)),'norm-shared-sync.only')  # while this list exists, only its files come along and nothing is removed
ALLOWED={l.strip() for l in open(ONLY,encoding='utf-8') if l.strip()} if os.path.exists(ONLY) else None
SKIP=('node_modules','__pycache__','target','.cache')
for d,ds,fs in os.walk(L):
    ds[:]=[x for x in ds if x not in SKIP and not (d==L and x.endswith('artifacts'))]
    for f in fs:
        if f=='Cargo.lock': continue
        p=os.path.join(d,f); q=F+p[len(L):]
        if os.path.exists(q) and filecmp.cmp(p,q,shallow=False): continue
        if ALLOWED is not None and p[len(L)+1:] not in ALLOWED: print('held back',p[len(L)+1:]); continue
        rust=f.endswith('.rs') or f=='Cargo.toml'
        print('RUST' if rust else 'copy',p[len(L)+1:])
        if not DRY and (not rust or '--rs' in sys.argv): os.makedirs(os.path.dirname(q),exist_ok=True); shutil.copy2(p,q); n+=1
removed=0
if os.path.isdir(L) and ALLOWED is None:
    for d,ds,fs in os.walk(F):
        ds[:]=[x for x in ds if x not in SKIP and not (d==F and x.endswith('artifacts')) and not os.path.islink(os.path.join(d,x))]
        for f in fs:
            q=os.path.join(d,f)
            if f in('Cargo.lock','.DS_Store') or os.path.exists(L+q[len(F):]): continue
            rust=f.endswith('.rs') or f=='Cargo.toml'
            print('remove RUST' if rust else 'remove',q[len(F)+1:])
            if not DRY and (not rust or '--rs' in sys.argv):
                os.remove(q); removed+=1; e=d
                while e!=F and not os.listdir(e) and not os.path.exists(L+e[len(F):]): os.rmdir(e); e=os.path.dirname(e)
EXTRA=('🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index/✏️s/🔌️plugins/📕️norm.json','🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️schema-catalog.json')
if '--rs' in sys.argv and not DRY:
    for name in EXTRA:
        p=os.path.join('/Users/ueli/Documents/semio',name); q=os.path.join(os.path.expanduser('~/norm-frozen'),name)
        if os.path.exists(p) and not (os.path.exists(q) and filecmp.cmp(p,q,shallow=False)): print('generated',name[-60:]); shutil.copy2(p,q); n+=1
print('copied',n,'removed',removed)
