#!/usr/bin/env python3
"""🎞️ Force-render AnlagenVerluste under the final (1080p30) profile."""
from __future__ import annotations
import sys
from pathlib import Path

ROOT = next(p for p in Path(__file__).resolve().parents if (p / "🧰️framework").is_dir())
sys.path.insert(0, str(ROOT))

import importlib
rt = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.⚙️runtime.🐍️")

calc = next(p for p in (ROOT / "🎓️teaching/🏛️architecture/⚡️energy/🔥️heating/🎬️clip").iterdir() if "calculation" in p.name)
segment = {
    "script": (calc.relative_to(ROOT / "🎓️teaching") / "🐍️.py").as_posix(),
    "scene": "AnlagenVerluste",
}
settings = {
    "language": "de",
    "profile": "final",
    "resolution": None,
    "fps": None,
    "audience": "speaker",
}
out_root = (ROOT / "videos").resolve()
media = out_root / "final" / "de" / "speaker" / "s" / "67"
media.mkdir(parents=True, exist_ok=True)
clip = rt.render_segment(segment, media, settings, force=True, log_output=True,
                         output_root=out_root / "final" / "de" / "speaker")
print("READY", clip, "size", clip.stat().st_size)
