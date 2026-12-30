"""🎭️ Applies every prepared change in turn order to a fresh copy of the tree and reports collisions; the real tree is only read.
Usage: python3 -I rehearse.py <base copy> <work folder> <steps.json> [--until <turn>]"""
import json,os,pathlib,shutil,subprocess,sys,time,tomllib,re

base,work,steps=map(pathlib.Path,sys.argv[1:4])
spec=json.loads(steps.read_text())
ticket=spec["ticket"]
shutil.rmtree(work,ignore_errors=True)
subprocess.run(["cp","-cR",str(base),str(work)],check=True)
env={**os.environ,"GIT_CEILING_DIRECTORIES":str(work.parent),"SEMIO_REPO_SELF_REINSTALL":"off"}
ports=work/ticket/"ports"
touched,broken={},set()

def run(args,extra=None):
    try: return subprocess.run(args,cwd=work,capture_output=True,text=True,env={**env,**(extra or {})},timeout=120)
    except subprocess.TimeoutExpired: return subprocess.CompletedProcess(args,124,"","did not end within 120 s")

marker=work.parent/(work.name+".marker")

def changed():
    out=subprocess.run(["find",".","-newer",str(marker),"-type","f"],cwd=work,capture_output=True,text=True,check=True).stdout
    return [line[2:] for line in out.split("\n") if line]

def parse(path):
    full=work/path
    try:
        if full.suffix==".json" and not full.name.startswith("tsconfig"): json.loads(full.read_text())
        elif full.suffix==".toml" or full.name=="Cargo.lock": tomllib.loads(full.read_text())
        elif full.suffix==".rs":
            r=subprocess.run(["rustfmt","--edition","2024","--emit","stdout"],input=full.read_text(),capture_output=True,text=True,timeout=120)
            errors=[l for l in r.stderr.split("\n") if l.startswith("error")]
            if errors: return errors[0]
    except Exception as error: return str(error)[:160]
    return None

def collision(output):
    lines=[]
    for m in list(re.finditer(r"patch failed: ([^\n]+?):(\d+)|error: ([^\n:]+?): (?:patch does not apply|already exists[^\n]*|No such file[^\n]*)",output))[:8]:
        path,line=m[1] or m[3],m[2] or "-"
        lines.append(f"  - `{path}` line {line}; changed before by: {', '.join(touched.get(path,['nobody (the tree moved under the patch)']))}")
    return lines or ["  - "+" / ".join(output.strip().split("\n")[-4:])[:500]]

channel=tomllib.loads((base/"rust-toolchain.toml").read_text())["toolchain"]["channel"]
cargo=next((pathlib.Path.home()/".rustup/toolchains").glob(channel+"-*/bin/cargo"))
cargo_env={**env,"CARGO_HOME":os.environ.get("REHEARSAL_CARGO_HOME") or str(next((p/"cargo-home" for p in base.resolve().parents if (p/"cargo-home").is_dir()),work.parent/"cargo-home")),"CARGO_NET_OFFLINE":"true"}

def tables(manifest):
    for scope in [manifest,manifest.get("workspace",{}),*manifest.get("target",{}).values()]:
        for key in ("dependencies","dev-dependencies","build-dependencies"): yield scope.get(key,{})
    yield from manifest.get("patch",{}).values()

def missing_paths(root):
    found=set()
    for folder,folders,files in os.walk(root):
        folders[:]=[f for f in folders if f not in ("node_modules",".git",".cache","target","🗑️generated") and not f.endswith("tickets")]
        if "Cargo.toml" not in files: continue
        here=pathlib.Path(folder); where=os.path.relpath(here/"Cargo.toml",root)
        try: manifest=tomllib.loads((here/"Cargo.toml").read_text())
        except Exception as error: found.add(f"{where}: {str(error)[:120]}"); continue
        for table in tables(manifest):
            for name,entry in table.items():
                if isinstance(entry,dict) and "path" in entry and not (here/entry["path"]/"Cargo.toml").is_file(): found.add(f"{where}: dependency {name} → no Cargo.toml at {entry['path']}")
        for kind in ("lib","bin","test","example","bench"):
            entries=manifest.get(kind,[])
            for entry in [entries] if isinstance(entries,dict) else entries:
                if "path" in entry and not (here/entry["path"]).is_file(): found.add(f"{where}: [{kind}] path {entry['path']} is missing")
        package=manifest.get("package",{})
        if isinstance(package.get("build"),str) and not (here/package["build"]).is_file(): found.add(f"{where}: build script {package['build']} is missing")
        if "workspace" in package and not (here/package["workspace"]/"Cargo.toml").is_file(): found.add(f"{where}: package.workspace {package['workspace']} has no Cargo.toml")
    return found

def cargo_findings(root):
    found=missing_paths(root)
    for manifest in ("Cargo.toml","🧰️framework/Cargo.toml"):
        for command in (["update","--workspace","--locked"],["metadata","--no-deps","--format-version","1"]):
            r=subprocess.run([str(cargo),*command,"--offline","--manifest-path",manifest],cwd=root,capture_output=True,text=True,env=cargo_env,timeout=600)
            if r.returncode: found.add(f"cargo {command[0]} {manifest}: "+" | ".join(l.strip() for l in r.stderr.replace(str(root.resolve()),".").replace(str(root),".").split("\n") if l.strip())[:700])
        if r.returncode: continue
        data=json.loads(r.stdout)
        lock=tomllib.loads((pathlib.Path(data["workspace_root"])/"Cargo.lock").read_text())["package"]
        locked={}
        for entry in lock:
            if "source" not in entry: locked[entry["name"]]={d.split()[0] for d in entry.get("dependencies",[])}
        for package in data["packages"]:
            name=package["name"]
            if name not in locked: found.add(f"Cargo.lock of {manifest}: no entry for {name}"); continue
            for lacking in sorted({d["name"] for d in package["dependencies"]}-locked[name]): found.add(f"Cargo.lock of {manifest}: {name} lacks {lacking}")
    return found

known=cargo_findings(work)
print(f"cargo check of the untouched copy: {len(known)} finding(s)",flush=True)
for line in sorted(known): print("  - base: "+line)
pending=[]

def cargo_after(turn):
    global known
    now=cargo_findings(work)
    for line in sorted(now-known): print(f"  - cargo after turn {turn}: {line}",flush=True)
    for line in sorted(known-now): print(f"  - cargo after turn {turn}: gone: {line}",flush=True)
    known=now

for step in spec["steps"]:
    turn,owner=step["turn"],step["owner"]
    if pending and pending[-1]!=turn: cargo_after(pending[-1]); pending.clear()
    if "--until" in sys.argv and turn==sys.argv[sys.argv.index("--until")+1]: break
    if step.get("done"): print(f"- turn {turn} ({owner}): done, in the live tree",flush=True); continue
    marker.touch(); time.sleep(0.05)
    if "bash" in step:
        name=step["bash"]
        r=run(["bash",str(ports/name)],{k:v.replace("{root}",str(work)).replace("ports:",str(ports)+"/") for k,v in step["env"].items()})
        state="applied" if r.returncode==0 else "FAILED"; output=r.stdout+r.stderr
    elif "patch" in step:
        name=step["patch"]
        files=[str(ports/p) for p in name.split()]
        forward=run(["git","apply","--check",*files])
        if forward.returncode==0:
            applied=run(["git","apply",*files]); state="applied" if applied.returncode==0 else "FAILED"; output=applied.stderr
        elif run(["git","apply","--check","-R",*files]).returncode==0: state,output="already in tree",""
        else: state,output="FAILED",forward.stderr
    elif "sh" in step:
        name=step["sh"]
        r=run(["sh",str(ports/name),str(work)])
        state="applied" if r.returncode==0 else "FAILED"; output=r.stdout+r.stderr
    elif "delete" in step:
        name=step["delete"]; missing=[]
        for line in (ports/name).read_text().split("\n"):
            if not line.strip(): continue
            target=(work/line.strip()).resolve()
            if not target.is_relative_to(work.resolve()) or target==work.resolve(): raise SystemExit("outside the copy: "+line)
            if target.is_dir(): shutil.rmtree(target)
            elif target.exists(): target.unlink()
            else: missing.append(line.strip())
        state="applied" if not missing else "FAILED"; output="missing in the copy: "+", ".join(missing)
    elif "tree" in step:
        name=step["tree"]
        words=name.split()
        r=run([sys.executable,"-I",str(work/words[0]),*words[1:]])
        state="applied" if r.returncode==0 else "FAILED"; output=r.stdout+r.stderr
    else:
        name=step["run"]
        words=name.split()
        r=run([sys.executable,"-B" if step.get("imports") else "-I",str(ports/words[0]),*[str(ports/w[6:]) if w.startswith("ports:") else str(work) if w=="{root}" else w for w in words[1:]]],step.get("env"))
        state="applied" if r.returncode==0 else "FAILED"; output=r.stdout+r.stderr
    notes=[]
    written=changed()
    if "delete" in step or any(pathlib.Path(w).name in ("Cargo.toml","Cargo.lock") for w in written): pending[:]=[turn]
    if state=="applied" and not written and "delete" not in step and not step.get("idle"): state,output="FAILED","the step changed no file (a script without its write flag?)"
    for path in written:
        if path.startswith(ticket): continue
        touched.setdefault(path,[]).append(f"{turn} {owner} ({name.split()[0]})")
        error=parse(path)
        if error and path not in broken: broken.add(path); notes.append(f"  - parse: `{path}`: {error}")
        elif not error: broken.discard(path)
    print(f"- turn {turn} ({owner}) `{name}`: {state}",flush=True)
    if state=="FAILED": print("\n".join(collision(output)),flush=True)
    if notes: print("\n".join(notes),flush=True)
if pending: cargo_after(pending[-1])
print(f"changed files: {len(touched)}; files that do not parse at the end: {len(broken)}")
for path in sorted(broken): print(f"- `{path}`: {touched.get(path)}")
