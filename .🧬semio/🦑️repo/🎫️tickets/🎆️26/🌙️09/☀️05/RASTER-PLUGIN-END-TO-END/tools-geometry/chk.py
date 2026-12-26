import sys,re,pathlib,subprocess,json,os,collections
T=pathlib.Path(sys.argv[1]); names=sys.argv[2:]
files=collections.defaultdict(list)
for n in names:
    for l in (T/(n+'.patch')).read_text(encoding='utf-8').splitlines():
        if l.startswith('+++ b/'): files[l[6:].split('\t')[0]].append(n)
print("files",len(files),"shared:",sum(len(v)>1 for v in files.values()))
for f,v in files.items():
    if len(v)>1: print("  ",f.split('modules/')[-1].split('✳️any/')[-1],[x[:18] for x in v])
bad=[]
B="/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun"
ts=[]
for f in files:
    p=pathlib.Path(f)
    if not p.exists(): bad.append(("missing",f)); continue
    if f.endswith('.rs'):
        r=subprocess.run(['rustfmt','--edition','2021'],input=p.read_bytes(),capture_output=True,env={**os.environ,'RUSTUP_TOOLCHAIN':'nightly-2026-07-20'})
        if r.returncode: bad.append(("rs",f,r.stderr.decode()[:200]))
    elif f.endswith('.json'):
        try: json.loads(p.read_text(encoding='utf-8'))
        except Exception as e: bad.append(("json",f,str(e)))
    elif f.endswith(('.ts','.tsx')): ts.append(f)
js='for (const f of process.argv.slice(1)) { try { new Bun.Transpiler({loader: f.endsWith("x")?"tsx":"ts"}).transformSync(await Bun.file(f).text()); } catch (e) { console.log("BAD "+f+" "+e.message) } }'
r=subprocess.run([B,'-e',js,'--',*ts],capture_output=True,text=True)
if r.stdout.strip() or r.returncode: bad.append(("ts",r.stdout[:400],r.stderr[:300]))
crates=collections.defaultdict(int)
for f in files:
    d=pathlib.Path(f).parent
    while d!=pathlib.Path('.'):
        c=d/'📦️packages'/'🦀️rust'/'Cargo.toml'
        if c.exists(): crates[str(c)]+=1; break
        d=d.parent
print("syntax problems:",bad if bad else "none"); print("ts",len(ts))
pathlib.Path('/private/tmp/claude-501/s/410251243752/scratchpad/crates.txt').write_text("\n".join(sorted(crates)),encoding='utf-8')
print("crates",len(crates))
