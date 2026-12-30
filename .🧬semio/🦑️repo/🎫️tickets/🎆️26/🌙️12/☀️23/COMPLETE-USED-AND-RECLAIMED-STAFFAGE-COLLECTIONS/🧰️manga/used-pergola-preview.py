"""🩹️ Renders one review sheet of `used-pergola` in manga: `python3 used-pergola-preview.py <name of the sheet> <preview flags>`.

The shared styled preview throws `BodyShapeError` on this asset, because the realistic drawing has `body` shapes that name realistic solids
(see ../requests.md). This runs a private copy that drops those shapes from the clone carrying the styled volume, as `../🧰️futuristic/preview-park.py`
does, retries when the renderer dies under load (exit 241), and moves the contact sheet to `🗑️generated/manga/review/used-pergola/used-pergola-<name>-contact.png`. The shared tool stays untouched.
"""
import glob, os, subprocess, sys
from pathlib import Path

K = Path(__file__).resolve().parents[1]
T2 = K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"
D = K / "🗑️generated/manga"
source = (T2 / "🧰️styled-model-preview.ts").read_text(encoding="utf-8")
for old, new in (
    ('const HERE = dirname(fileURLToPath(import.meta.url));', f'const HERE = "{T2}";'),
    ('from "./🧰️retro/depth-raster.ts"', f'from "{T2}/🧰️retro/depth-raster.ts"'),
    ('const query = flags.has("clip")', 'for (const view of Object.keys(clone.representations[`${scale}`]?.geometry ?? {})) clone.representations[`${scale}`].geometry[view] = clone.representations[`${scale}`].geometry[view].filter((shape: any) => shape.kind !== "body");\nconst query = flags.has("clip")'),
):
    if source.count(old) != 1:
        raise SystemExit(f"preview changed, cannot patch: {old}")
    source = source.replace(old, new)
copy = D / "used-pergola-preview.ts"
copy.write_text(source, encoding="utf-8")
name, flags = sys.argv[1], sys.argv[2:]
scale = flags[flags.index("--scale") + 1]
bun = sorted(glob.glob(os.path.expanduser("~/Library/Caches/semio/runtimes/bun/*/bun")))[0]
sheet = D / "manga" / f"used-pergola-s{scale}-contact.png"
sheet.unlink(missing_ok=True)
for attempt in range(4):
    run = subprocess.run(["python3", str(K / "slot.py"), bun, str(copy), "--asset", "used-pergola", "--style", "manga", "--out", str(D), *flags], cwd=K.parents[6])
    if run.returncode == 0 and sheet.is_file():
        break
else:
    raise SystemExit(f"no sheet written in four runs (exit {run.returncode})")
target = D / "review/used-pergola" / f"used-pergola-{name}-contact.png"
target.parent.mkdir(parents=True, exist_ok=True)
sheet.replace(target)
print(target.name)
