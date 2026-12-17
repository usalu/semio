"""🦀️ Pre-flight for the sourcing launch's Rust graph: checks the descriptor emitter (host) and the four sourcing components (wasm32-wasip2) with plain cargo, and with --fix resets each file that carries an error and that the replica changed after the baseline cut (PREFLIGHT_CUT, else the newest) to that cut's copy (backup under 🗑️generated/preflight-restore), until the graph checks clean or nothing is left to reset."""
import json,os,pathlib,shutil,subprocess,sys
root=pathlib.Path("/Users/ueli/Documents/semio");cuts=pathlib.Path.home()/".lv/o/3f08/c";backup=pathlib.Path(__file__).parent/"🗑️generated/preflight-restore"
scratch="/private/tmp/claude-501/s/887728609933/scratchpad";rustc=str(pathlib.Path.home()/".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc")
cut=cuts/os.environ["PREFLIGHT_CUT"] if os.environ.get("PREFLIGHT_CUT") else max((p for p in cuts.iterdir() if not p.name.startswith(".")),key=lambda p:p.stat().st_mtime)
plugin="✏️s/🔌️plugins/🪵️sourcing/🧩️extensions"
targets=[("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/📦️packages/🦀️rust/Cargo.toml",None,"tgt"),("🌎️hub/🧩️compositions/🪵️sourcing/🧩️component/📦️packages/🦀️rust/Cargo.toml","wasm32-wasip2","tgtw")]+[(f"{plugin}/{n}/🧩️component/📦️packages/🦀️rust/Cargo.toml","wasm32-wasip2","tgtw") for n in ("🧱️slabs","🪟️windows","🪵️beams")]
def check():
    errors={}
    for manifest,target,directory in targets:
        command=[str(pathlib.Path.home()/".local/bin/cargo"),"check","--keep-going","--offline","-j","6","--message-format=json","--config",f'build.rustc="{rustc}"',"--config",'build.rustc-wrapper=""',"--config",'build.rustc-workspace-wrapper=""',"--target-dir",f"{scratch}/{directory}","--manifest-path",str(root/manifest)]+(["--target",target] if target else [])
        out=subprocess.run(command,capture_output=True,text=True,env={**os.environ,"RUSTC":rustc,"RUSTC_WRAPPER":"","CARGO_INCREMENTAL":"0"})
        for line in out.stdout.splitlines():
            try:row=json.loads(line)
            except ValueError:continue
            message=row.get("message") or {}
            if row.get("reason")=="compiler-message" and message.get("level")=="error":
                for span in message.get("spans",[]):
                    if span.get("is_primary"):errors.setdefault(str(pathlib.Path(span["file_name"]).resolve()),message["message"].splitlines()[0])
        for line in out.stderr.splitlines():
            if line.startswith("error") and "could not compile" not in line and "aborting" not in line:errors.setdefault("(cargo) "+line[:200],line[:200])
    return errors
reset=set()
while True:
    errors=check()
    if not errors:print(f"rust preflight ok (cut {cut.name}; reset {sorted(reset) or 'none'})");sys.exit(0)
    for file,message in sorted(errors.items()):print(f"{message} @ {file.replace(str(root)+'/','')}")
    if "--fix" not in sys.argv:sys.exit(1)
    nxt=[]
    for file in errors:
        if file.startswith("(cargo)"):continue
        relative=pathlib.Path(file).relative_to(root) if file.startswith(str(root)) else None
        if relative is None or str(relative) in reset:continue
        source=cut/relative
        if source.exists() and (root/relative).stat().st_mtime>cut.stat().st_mtime and source.read_bytes()!=(root/relative).read_bytes():nxt.append(relative)
    if not nxt:print("rust preflight: nothing left to reset");sys.exit(1)
    for relative in nxt:
        saved=backup/relative;saved.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(root/relative,saved);shutil.copyfile(cut/relative,root/relative);reset.add(str(relative));print(f"reset {relative}")
