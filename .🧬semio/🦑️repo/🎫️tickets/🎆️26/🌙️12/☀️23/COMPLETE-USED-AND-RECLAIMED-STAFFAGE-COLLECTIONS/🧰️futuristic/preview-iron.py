"""🩹 Runs the shared styled preview on a private copy that drops the realistic `body` shapes from the clone carrying the styled volume, so assets whose realistic drawing names its own solids (rose sprays, planting) can be previewed: `python3 preview-iron.py <preview flags>`.

The shared tool stays untouched; the copy is written to `🗑️generated/futuristic/` on every run. See ../requests.md.
"""
import glob, os, subprocess, sys
from pathlib import Path

K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
T2 = K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"
source = (T2 / "🧰️styled-model-preview.ts").read_text(encoding="utf-8")
swaps = (
    ('const HERE = dirname(fileURLToPath(import.meta.url));', f'const HERE = {str(T2)!r};'.replace("'", '"')),
    ('from "./🧰️retro/depth-raster.ts"', f'from "{T2}/🧰️retro/depth-raster.ts"'),
    ('const query = flags.has("clip")', 'for (const view of Object.keys(clone.representations[`${scale}`]?.geometry ?? {})) clone.representations[`${scale}`].geometry[view] = clone.representations[`${scale}`].geometry[view].filter((shape: any) => shape.kind !== "body");\nconst query = flags.has("clip")'),
)
for old, new in swaps:
    if source.count(old) != 1:
        raise SystemExit(f"preview changed, cannot patch: {old}")
    source = source.replace(old, new)
copy = K / "🗑️generated/futuristic/preview-body-iron.ts"
copy.parent.mkdir(parents=True, exist_ok=True)
copy.write_text(source, encoding="utf-8")
bun = sorted(glob.glob(os.path.expanduser("~/Library/Caches/semio/runtimes/bun/*/bun")))[0]
raise SystemExit(subprocess.run(["python3", str(K / "slot.py"), bun, str(copy), *sys.argv[1:]], cwd=K.parents[6]).returncode)
