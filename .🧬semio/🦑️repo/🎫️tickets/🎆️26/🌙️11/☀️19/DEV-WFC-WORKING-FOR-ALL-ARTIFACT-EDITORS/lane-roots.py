"""🧭️ Which source roots the units of every build lane were compiled from, by the absolute paths their fingerprints check: `[LANES=<store>/.cache/b/r/m/u/l] lane-roots.py [<lane to list>]`."""
import os,re,glob,collections,sys,time
L=os.environ.get('LANES','/Users/ueli/Documents/semio/.cache/b/r/m/u/l')
def root(p):
    for key,mark in (('serve2','/.cache/semio-wfc/serve2/'),('tree2','/.cache/semio-wfc/tree2/'),('tree','/.cache/semio-wfc/tree/'),('health','/.l/3f08/s/compile-health/'),('sealed','/.l/3f08/'),('live','/Users/ueli/Documents/semio/')):
        if mark in p: return key
    return None
for lane in sorted(os.listdir(L)):
    if not os.path.isdir(L+'/'+lane): continue
    for prof in sorted(os.listdir(L+'/'+lane)):
        b=f'{L}/{lane}/{prof}/build'
        if not os.path.isdir(b): b2=glob.glob(f'{L}/{lane}/{prof}/*/build')
        else: b2=[b]
        for b in b2:
            c=collections.Counter(); names=collections.defaultdict(list)
            for f in glob.iglob(b+'/*/*/fingerprint/dep-*'):
                data=open(f,'rb').read()
                roots={root(m.decode('utf8','replace')) for m in re.findall(rb'/Users/[^\x00-\x1f]*?\.(?:rs|json|toml|tsv|md)',data) if b'/.cargo/' not in m and b'/.cache/b/' not in m and b'/.rustup/' not in m}
                roots.discard(None)
                k=tuple(sorted(roots)) or ('relative-only',)
                c[k]+=1; names[k].append(f.split('/build/')[1].split('/')[0])
            if c: print(lane,b.split(lane+'/')[1],dict((('+'.join(k)),v) for k,v in c.items()))
            if len(sys.argv)>1 and sys.argv[1]==lane:
                for k,v in names.items(): print('  ','+'.join(k),sorted(set(v)))
