import os,re,subprocess,json,sys,collections
R='/Users/ueli/Documents/semio'
SKIP={'node_modules','target','dist','.cache','🗑️generated','bazel-out','.nx','.git','generated'}
TOP_SKIP={'.🧬semio','staged','temp','tmp','test-results','holder','fl','native','--print','-vV','undefined','bazel-out','node_modules','dist','🧬semio-tmp-unused'}
BUN=re.compile(r"""(?:from\s*|require\()\s*['"]bun:test['"]""")
VIT=re.compile(r"""(?:from\s*|require\()\s*['"]vitest['"]""")
TSX=('.ts','.tsx','.mts','.js','.mjs')
def walk():
    for top in sorted(os.listdir(R)):
        if top in TOP_SKIP or not os.path.isdir(os.path.join(R,top)) or os.path.islink(os.path.join(R,top)):continue
        for d,ds,fs in os.walk(os.path.join(R,top)):
            ds[:]=sorted(x for x in ds if x not in SKIP and not os.path.islink(os.path.join(d,x)))
            for f in sorted(fs):
                yield os.path.relpath(os.path.join(d,f),R)
def classify(path):
    parts=path.split('/')
    if path.endswith(TSX):
        try:t=open(os.path.join(R,path),errors='ignore').read()
        except:return None
        b=bool(BUN.search(t));v=bool(VIT.search(t))
        if not(b or v):return None
        return ('both' if b and v else 'bun-test' if b else 'vitest',t)
    if path.endswith('_test.go'):return ('go-test','')
    if path.endswith('.rs') and ('🧪️tests' in parts[:-1] or 'tests' in parts[:-1]):return ('cargo-test','')
    return None

def universe(tracked_only=True):
    cmd=['git','-C',R,'ls-files','-z']+([] if tracked_only else ['-o','--exclude-standard'])
    out=subprocess.run(cmd,capture_output=True).stdout.decode().split('\0')
    return [p for p in out if p and not p.startswith('.🧬semio/') and not any(c in SKIP for c in p.split('/')[:-1]) and p.split('/')[0] not in TOP_SKIP and os.path.isfile(os.path.join(R,p))]
if __name__=='__main__':
    out=sys.argv[1]
    rows=[]
    for p in sorted(set(universe(True)+universe(False))):
        k=classify(p)
        if k:rows.append([p,k[0]])
    json.dump(rows,open(out,'w'),ensure_ascii=False)
    print(collections.Counter(k for _,k in rows))
