"""👀 Coordinator watch: prints a line per finished chunk, per new rule/tool note, and on low disk."""
import shutil, subprocess, time
from pathlib import Path

HERE = Path(__file__).resolve().parent
STAFFAGE = HERE.parents[6] / "🎓️teaching" / "🏛️architecture" / "🧍️staffage"
MANIFEST = HERE.parent.parent / "☀️29" / "STAFFAGE-STYLES-REALISTIC-GOOFY-AQUARELL-MANGA-FUTURISTIC-RETRO" / "🧰️manifest-styles.py"
seen = set(str(p) for p in HERE.glob("🔒️claims/*/*/done")) | set(p.name for p in HERE.glob("🎚️*.md")) | set(p.name for p in HERE.glob("🧾️tools-ready.md"))
while True:
    completed = sorted(p for p in HERE.glob("🔒️claims/*/*/done") if str(p) not in seen)
    if completed:
        result = subprocess.run(["repo", "tools", "exec", "--light", "python", "--", str(MANIFEST), str(STAFFAGE)], capture_output=True, text=True)
        if result.returncode:
            print(f"MANIFEST ERROR {result.stderr or result.stdout}", flush=True)
        else:
            for p in completed:
                seen.add(str(p))
                print("DONE", p.parent.parent.name, p.parent.name, flush=True)
    for p in list(HERE.glob("🎚️*.md")) + list(HERE.glob("🧾️tools-ready.md")):
        if p.name not in seen:
            seen.add(p.name); print("NEW", p.name, flush=True)
    free = shutil.disk_usage(Path.home()).free / 2**30
    if free < 6:
        print(f"LOWDISK {free:.1f}G", flush=True)
    time.sleep(60)
