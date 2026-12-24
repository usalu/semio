"""📸️ Clones the live tree once into ~/.frz/live-1223 (APFS, no target, caches, node_modules or tickets), exactly as it is: live-base-clone.py [--replace]"""
import importlib.util, os, pathlib, shutil, sys, time

HERE = pathlib.Path(__file__).resolve().parent
DEST = pathlib.Path(os.environ.get("LIVE_BASE", str(pathlib.Path.home() / ".frz" / "live-1223")))
os.environ["FROZEN"] = str(DEST)
spec = importlib.util.spec_from_file_location("frozen", HERE / "frozen-build.py")
frozen = importlib.util.module_from_spec(spec)
spec.loader.exec_module(frozen)

if DEST.exists():
    if "--replace" not in sys.argv or not (DEST / ".live-base").is_file(): raise SystemExit(f"{DEST} exists; pass --replace to renew a copy this script made")
    shutil.rmtree(DEST)
started, count = time.time(), 0
os.makedirs(DEST)
(DEST / ".live-base").write_text(time.strftime("%F %T\n"))
with os.scandir(frozen.LIVE) as entries:
    for entry in entries:
        to = DEST / entry.name
        if entry.name in frozen.TOP_SKIPPED: continue
        if entry.is_symlink(): frozen.copy_link(entry.path, to)
        elif entry.is_dir(): count += frozen.clone_tree(entry.path, str(to))
        elif entry.is_file(): frozen.clonefile(entry.path, str(to)); count += 1
(DEST / ".metadata_never_index").touch()
os.symlink(os.path.realpath(frozen.LIVE / "node_modules"), DEST / "node_modules")
print(f"cloned {count} files in {time.time() - started:.0f} s to {DEST}")
