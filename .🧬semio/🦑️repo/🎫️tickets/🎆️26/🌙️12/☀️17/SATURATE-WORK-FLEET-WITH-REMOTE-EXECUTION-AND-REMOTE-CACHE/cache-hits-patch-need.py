"""🧮️ Builds stage-need: the type check's declared need becomes the peak measured on the hub plus a margin, and declared and learned peaks up to 16 GB count (above 8 GB they were thrown away, so a 10.5 GB check was booked as 3600 MB).
The vectors are rewritten by their own Python oracles in a scratch copy. Argument `test` leaves the two schemas as they are (red run: vectors of the new rule against the old one)."""
import os,sys,json,shutil,hashlib,subprocess,tempfile
ROOT='/Users/ueli/Documents/semio/'; D=os.path.expanduser('~/.local/share/semio/cache-hits'); S=D+'/stage-need'
R='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/'
NEED=R+'🌡️load/🧮️need/🧬️schema/🔣️.json'; CHECKOUT=R+'🚀️offload/🔬️checkout-test/🧬️schema/🔣️.json'
ORACLES=[R+'🧪️tests/'+name+'/' for name in ('🧮️need-admission','🧮️need-placement','🎟️lease')]
HELPER='🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py'
shutil.rmtree(S,ignore_errors=True); os.makedirs(S+'/base'); bases={}
def stage(path,text):
    live=open(ROOT+path,'rb').read()
    if text.encode()==live: return
    sha=hashlib.sha256(live).hexdigest(); bases[path]=sha
    os.makedirs(os.path.dirname(S+'/tree/'+path),exist_ok=True); open(S+'/base/'+sha,'wb').write(live); open(S+'/tree/'+path,'w').write(text)
def edited(path,*pairs):
    t=open(ROOT+path).read()
    for old,new in pairs:
        assert t.count(old)==1,(path,old); t=t.replace(old,new)
    return t
row='"typecheck": {"megabytes": 3600, "measuredMegabytes": 3171, "lowerBound": true, "source": "H146 on g1-m10: the runner stopped the library typecheck at 3072 MB, a worker held 3268 MB; the typecheck file-budget row is 3600 MB"}'
new='"typecheck": {"megabytes": 12288, "measuredMegabytes": 10510, "lowerBound": false, "source": "physical footprint of the one compiler process of land checks on g1-server, 2026-12-23, every 2 s: 10241 to 10510 MB for programs of the library (8630 files), 590 MB for a program of 831 files; the class keeps a library check off 16 GB machines, a smaller program is booked by its learned peak"}'
need=edited(NEED,(row,new),('"declared": {"minimumMegabytes": 512, "maximumMegabytes": 8192,','"declared": {"minimumMegabytes": 512, "maximumMegabytes": 16384,'))
checkout=edited(CHECKOUT,('"maximumMegabytes": 8192','"maximumMegabytes": 16384'))
scratch=tempfile.mkdtemp(prefix='need-')
def put(path,text=None):
    os.makedirs(os.path.dirname(os.path.join(scratch,path)),exist_ok=True)
    shutil.copyfile(ROOT+path,os.path.join(scratch,path)) if text is None else open(os.path.join(scratch,path),'w').write(text)
shutil.copytree(ROOT+os.path.dirname(HELPER),os.path.join(scratch,os.path.dirname(HELPER))); put(NEED,need)
for folder in ORACLES:
    put(folder+'🐍️.py'); put(folder+'🔣️.json')
    subprocess.run([sys.executable,'-I',os.path.join(scratch,folder+'🐍️.py')],check=True,env={**os.environ,'SEMIO_FIXTURES_UPDATE':'1'})
    subprocess.run([sys.executable,'-I',os.path.join(scratch,folder+'🐍️.py'),'--check'],check=True)
    stage(folder+'🔣️.json',open(os.path.join(scratch,folder+'🔣️.json')).read())
if sys.argv[1:]!=['test']:
    stage(NEED,need); stage(CHECKOUT,checkout)
shutil.rmtree(scratch)
json.dump({'version':1,'id':'stage-need','lane':'fleet-cache-hits','title':'type check need covers its measured peak','bases':bases,'deletes':[]},open(S+'/stage.json','w'),ensure_ascii=False,indent=1)
for path in bases: print(path.split('remote-execution/')[1])
