import json,os,hashlib,subprocess,shutil,pathlib,sys
T=pathlib.Path('/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END')
L=pathlib.Path('/Users/ueli/Documents/semio'); N=pathlib.Path('/private/tmp/l2n')
W=pathlib.Path('/private/tmp/claude-501/s/410251243752/scratchpad/whole'); shutil.rmtree(W,ignore_errors=True); (W/'a').mkdir(parents=True); (W/'b').mkdir()
m=json.load(open(T/'landing-l2n-2026-12-24.manifest.json',encoding='utf-8'))
h=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
moved=[]; binary=[]; base={}
for r in m['entries']:
    p=r['path']
    if r['action']!='new':
        d=W/'a'/p; d.parent.mkdir(parents=True,exist_ok=True); shutil.copyfile(L/p,d); base[p]=h(d)
        if r.get('live') and base[p]!=r['live']: moved.append(p)
    if r['action']!='delete':
        d=W/'b'/p; d.parent.mkdir(parents=True,exist_ok=True); shutil.copyfile(N/p,d)
        if b'\0' in d.read_bytes(): binary.append(p)
r=subprocess.run(['git','-c','core.quotepath=false','diff','--no-index','--binary','--no-renames','--src-prefix=','--dst-prefix=','a','b'],cwd=W,capture_output=True)
assert r.returncode==1,r.stderr[:300]
out=T/'l2n-whole-against-live-2026-12-25.patch'; out.write_bytes(r.stdout)
(T/'l2n-whole-against-live-2026-12-25.base.json').write_text(json.dumps({"patch":out.name,"sha256":h(out),"rows":[{"path":x['path'],"action":x['action'],"base":base.get(x['path']),"result":x.get('result')} for x in m['entries']]},ensure_ascii=False,indent=1),encoding='utf-8')
V=W/'verify'; shutil.copytree(W/'a',V)
a=subprocess.run(['git','apply','--whitespace=nowarn',str(out)],cwd=V,capture_output=True)
bad=[x['path'] for x in m['entries'] if (x['action']=='delete')==(V/x['path']).exists() or (x['action']!='delete' and h(V/x['path'])!=h(N/x['path']))]
print('rows',len(m['entries']),'patch MB',round(len(r.stdout)/1e6,1),'binary',len(binary),'live moved during run',len(moved),'apply',a.returncode,a.stderr.decode()[:300],'mismatches',len(bad),bad[:3])
