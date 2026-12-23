"""👀️ Waits, reading only, until the replica engine declares `unchecked` once and no replica or dashboard file changed for ten minutes."""
import os, sys, time

modules = "🧰️framework/🛍️products/🦑️repo/🔨️modules/"
replica, dashboard = modules + "🤝️shared-worktree/🔁️replica", modules + "🎛️dashboard"
engine = replica + "/⚙️engine/🦀️.rs"
deadline = time.time() + float(sys.argv[1])
while time.time() < deadline:
    declarations = open(engine, encoding="utf-8").read().count("pub unchecked: BTreeMap")
    newest = 0.0
    for top in (replica, dashboard):
        for folder, names, files in os.walk(top):
            names[:] = [n for n in names if n not in ("node_modules", "target", "__pycache__", ".cache")]
            for name in files:
                try:
                    newest = max(newest, os.stat(os.path.join(folder, name)).st_mtime)
                except OSError:
                    pass
    quiet = (time.time() - newest) / 60
    print(time.strftime("%H:%M"), "declarations", declarations, "quiet minutes", round(quiet, 1), flush=True)
    if declarations == 1 and quiet >= 10:
        print("consistent")
        sys.exit(0)
    time.sleep(120)
sys.exit(1)
