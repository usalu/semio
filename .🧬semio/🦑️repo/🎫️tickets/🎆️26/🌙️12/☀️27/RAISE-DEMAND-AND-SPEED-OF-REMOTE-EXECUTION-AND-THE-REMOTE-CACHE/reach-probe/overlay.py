import os,re,shutil,subprocess,sys,glob
LIVE='/Users/ueli/Documents/semio';O='/Users/ueli/.local/share/semio/reach-probe/overlay-'+sys.argv[1]
S='/Users/ueli/.local/share/semio/no-cut-yet-asks-again-stage/tree'
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/'
rx=re.compile(r'''(?:from\s*|import\s*\(?\s*|new URL\(\s*)["'](\.{1,2}/[^"']+)["']''')
starts=[L+t for t in sys.argv[2:]]
seen=set();todo=list(starts)
while todo:
    p=os.path.normpath(todo.pop())
    if p in seen or not os.path.isfile(os.path.join(LIVE,p)):continue
    seen.add(p)
    if p.endswith(('.ts','.tsx','.mjs','.js')):
        todo+=[os.path.join(os.path.dirname(p),m) for m in rx.findall(open(os.path.join(LIVE,p),encoding='utf8',errors='replace').read())]
for t in starts:
    for f in glob.glob(os.path.join(LIVE,os.path.dirname(t),'*')):
        if os.path.isfile(f):seen.add(os.path.relpath(f,LIVE))
seen.add('package.json')
shutil.rmtree(O,ignore_errors=True)
def put(src,rel):
    d=os.path.join(O,rel);os.makedirs(os.path.dirname(d),exist_ok=True);shutil.copy(src,d)
for p in seen:put(os.path.join(LIVE,p),p)
T='🌐️remote-execution/🚀️offload/🔬️checkout-test/'
for base,_,files in os.walk(S):
    for f in files:
        rel=os.path.relpath(os.path.join(base,f),S)
        if sys.argv[1]=='green' or '🧪️tests' in rel:put(os.path.join(base,f),rel)
os.symlink(LIVE+'/node_modules',O+'/node_modules')
print(len(seen),'files',O)
