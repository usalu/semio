#!/usr/bin/env python3
"""🧷️ Brings the lock files of plugin workspaces whose unit tests only need other versions of packages the hub already holds to those versions: python3 align-test-locks.py [--write]. Reads unit-tests-view.json of the fleet session; a file stays only if cargo accepts it offline with --locked. For the view only, these files are not landed."""
import pathlib, subprocess, sys
if "--check" not in sys.argv and subprocess.run([sys.executable, str(pathlib.Path(__file__).resolve().parents[0] / "view-may-write.py")]).returncode:
    sys.exit(1)
import json,glob,re,os,subprocess,sys,collections
os.chdir('/Users/ueli/Documents/semio'); T=glob.glob(os.getcwd()+'/.🧬semio/🦑️repo/🎫️tickets/*26/*12/*22/COMPLETE-SEMIO-MCP*')[0]; V='.cache/live-tree/view'
d=json.load(open(T+'/🗑️generated/fleet/unit-tests-view.json',encoding='utf8')); held=collections.defaultdict(set)
for l in ('Cargo.lock','🌎️hub/Cargo.lock'):
    for n,v in re.findall(r'name = "([^"]+)"\nversion = "([^"]+)"\nsource',open(f'{V}/{l}',encoding='utf8').read()): held[n].add(v)
rows=[r for r in d if r['news'] and all(n.split()[0] in held for n in r['news'])]; by=collections.defaultdict(list); [by[r['own']].append(r) for r in rows]
for own,rs in by.items():
    print('##',own.split('🔌️plugins/')[1],len(rs),'crates',sum(r['tests'] for r in rs),'tests')
    for n in sorted({n for r in rs for n in r['news']}): print('    ',n,'| shared has',sorted(held[n.split()[0]]))
    r=subprocess.run([sys.executable,T+'/align-lock.py',V,own,'🌎️hub/Cargo.lock','--package='+rs[0]['crate']],capture_output=True,text=True); print('   ',r.returncode,(r.stdout[-900:]+r.stderr[-400:]).replace('\n','\n    '))
if '--write' in sys.argv:
    print('=== WRITE'); B=os.path.expanduser('~/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin'); env=dict(os.environ,PATH=B+':'+os.environ['PATH'],RUSTC=B+'/rustc',CARGO_BUILD_RUSTC=B+'/rustc',RUSTC_WRAPPER='',CARGO_BUILD_RUSTC_WRAPPER='',CARGO_HOME=os.getcwd()+'/.cache/native-mcp/home')
    f=T+'/live-tree/rehearsal.tsv'; table={l.rstrip('\n').split('\t')[2]:l.rstrip('\n') for l in open(f,encoding='utf8')}
    ext=lambda t:set(re.findall(r'name = "([^"]+)"\nversion = "([^"]+)"\nsource',t))
    for own,rs in by.items():
        if any(x in own for x in ('📸️remodel','🌍️gis')): continue
        p=own+'/Cargo.lock'; q=f'{V}/{p}'; old=open(q,encoding='utf8').read()
        subprocess.run([sys.executable,T+'/align-lock.py',V,own,'🌎️hub/Cargo.lock','--package='+rs[0]['crate'],'--write'],stdout=subprocess.DEVNULL); new=open(q+'.aligned',encoding='utf8').read(); os.unlink(q+'.aligned'); open(q,'w',encoding='utf8').write(new)
        run=lambda *a: subprocess.run([B+'/cargo','update','--workspace','--offline',*a,'--manifest-path',os.path.abspath(f'{V}/{own}/Cargo.toml')],env=env,capture_output=True,text=True)
        r=run('--locked')
        if r.returncode: run(); r=run('--locked')
        now=open(q,encoding='utf8').read(); strange=[x for x in ext(now)-ext(old) if x[1] not in held[x[0]]]
        ok=r.returncode==0 and not strange and now!=old
        if not ok: open(q,'w',encoding='utf8').write(old)
        else: table[p]='merged\t-\t'+p
        left={x[0] for x in ext(now)}&{n.split()[0] for r2 in rs for n in r2['news']}; print('kept' if ok else 'PUT BACK',own.split('🔌️plugins/')[1][-70:],strange[:4],r.stderr[-250:] if r.returncode else '','still new:',[f'{n} {v}' for n,v in sorted(ext(now)) if v not in held[n] and f'{n} {v}' in {m for r2 in rs for m in r2['news']}])
    open(f,'w',encoding='utf8').write(''.join(table[p]+'\n' for p in sorted(table)))
