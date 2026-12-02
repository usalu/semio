"""🖼️ Inspect watercolour objects and vehicles at all eligible scales."""
import json
import subprocess
import sys
from pathlib import Path

here = Path(__file__).resolve().parent
generated = here.parent / "🗑️generated/aquarell"
catalog = Path("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog")

for path in sys.argv[1:]:
    category, slug = path.split("/")
    asset = json.loads((catalog / path / "🔣️.json").read_text())["asset"]
    clip = asset["presentation"]["defaultClip"]
    for scale, motion in [(50, False), (100, False), (200, False), (500, False), (100, True)]:
        options = ["--clip", clip, "--t", "0.32"] if motion else []
        args = ["repo", "tools", "exec", "--light", "bun", "--", str(here / "c-look.ts"), "--asset", slug, "--scale", str(scale), "--tall", "260", *options]
        result = subprocess.run(args, capture_output=True, text=True)
        suffix = "-" + clip if motion else ""
        (generated / f"review-{slug}-{scale}{suffix}.txt").write_text(result.stdout)
        if result.returncode:
            sys.exit(result.stderr)
    subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", str(here / "review-board.ts"), slug], check=True)
    print(slug, flush=True)
