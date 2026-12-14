"""▶️ Render complete teaching videos with progress and keyboard cancellation."""

from __future__ import annotations

import importlib
import sys
from pathlib import Path

_WORKSPACE_ROOT = next(p for p in Path(__file__).resolve().parents if (p / "🧰️framework").is_dir())
if str(_WORKSPACE_ROOT) not in sys.path:
    sys.path.insert(0, str(_WORKSPACE_ROOT))

import argparse
import math
import os
import subprocess

sys.dont_write_bytecode = True

_video_module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.⚙️runtime.🐍️")
compose_videos = _video_module.compose_videos
live_scene = _video_module.live_scene
load_manifest = _video_module.load_manifest
LIVE_RENDERERS = _video_module.LIVE_RENDERERS
_profile = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.🎚️profile.🐍️")
_audience = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.👥️audience.🐍️")
_system_speech = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔊️speech.🖥️system.🐍️")
_output = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.📁️output.🐍️")


def main(argv: list[str] | None = None) -> int:
    """🎬 Render the selected lessons in curriculum order beneath one output root."""
    for stream in (sys.stdout, sys.stderr):
        if hasattr(stream, "reconfigure"):
            stream.reconfigure(encoding="utf-8")
    videos = load_manifest(source_ids=[])
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--language", choices=("en", "de"), required=True, help="Explicit virtual UI language")
    parser.add_argument("--audience", action="append", choices=_audience.audiences(), help="Video variant; omitted renders Speaker and Spectator")
    parser.add_argument("--video", action="append", choices=[video["id"] for video in videos])
    parser.add_argument("--chapter", action="append", choices=[chapter["scene"] for video in videos for chapter in video["chapters"]], help="Render selected chapters with the same source selections")
    parser.add_argument("--live", action="store_true", help="Realtime Manim preview of one authored scene (OpenGL window by default)")
    parser.add_argument("--script", type=Path, help="Authored scene script for --live (teaching-relative or absolute)")
    parser.add_argument("--scene", help="Scene class name for --live")
    parser.add_argument("--renderer", choices=LIVE_RENDERERS, default="cairo", help="Live preview renderer; Cairo opens the player after the scene (compatible with teaching morphs), OpenGL streams frames when the scene graph allows")
    parser.add_argument("--write-movie", action="store_true", help="Also write an mp4 during an OpenGL live preview")
    parser.add_argument("--output-root", type=Path)
    parser.add_argument("--jobs", type=int, default=max(1, min(4, (os.cpu_count() or 2) - 1)), help="Global concurrent segment limit")
    parser.add_argument("--log-output", action="store_true", help="Save immutable per-segment attempt logs")
    parser.add_argument("--profile", choices=_profile.NAMES, required=True, help="Explicit render profile: preview (480p15, swap morphs) or final (1080p30, full morphs)")
    parser.add_argument("--resolution", help="Optional width,height override for complete preview renders")
    parser.add_argument("--fps", type=float, help="Optional frame rate override")
    parser.add_argument("--force", action="store_true")
    parser.add_argument("--concat-only", action="store_true")
    parser.add_argument("--no-play", action="store_true")
    parser.add_argument("--play", action="store_true")
    args = parser.parse_args(argv)
    if args.live and (args.video or args.chapter or args.force or args.concat_only or args.play or args.no_play or args.log_output):
        parser.error("--live cannot be combined with curriculum compose options")
    if args.live and (args.script is None or not args.scene):
        parser.error("--live requires --script and --scene")
    if not args.live and (args.script is not None or args.scene or args.write_movie):
        parser.error("--script, --scene and --write-movie require --live")
    if args.force and args.concat_only:
        parser.error("--force and --concat-only cannot be combined")
    if args.jobs < 1:
        parser.error("--jobs must be positive")
    if args.fps is not None and (not math.isfinite(args.fps) or args.fps <= 0):
        parser.error("--fps must be positive")
    if args.resolution:
        dimensions = args.resolution.split(",")
        if len(dimensions) != 2 or not all(value.isdigit() and int(value) > 0 and int(value) % 2 == 0 for value in dimensions):
            parser.error("--resolution requires two positive even dimensions: width,height")
        if abs(int(dimensions[0]) / int(dimensions[1]) - 16 / 9) > 0.01:
            parser.error("--resolution requires a 16:9 virtual UI canvas")
    if args.output_root:
        os.environ["SEMIO_TEACHING_OUTPUT_ROOT"] = str(args.output_root.resolve())
    notice = _system_speech.silent_render_notice(args.language, _output.output_root() / "speech" / args.language)
    if notice:
        print(notice, file=sys.stderr, flush=True)
    try:
        if args.live:
            audience = (args.audience or ["speaker"])[0]
            print(f"[audience] Live preview as {audience}", flush=True)
            clip = live_scene(args.script, args.scene, language=args.language, audience=audience, profile=args.profile,
                              renderer=args.renderer, resolution=args.resolution, fps=args.fps,
                              write_movie=args.write_movie, output_root=args.output_root)
            if clip is not None:
                print(f"[live] Wrote {clip}", flush=True)
            return 0
        for audience in dict.fromkeys(args.audience or _audience.audiences()):
            print(f"[audience] Rendering {audience}", flush=True)
            compose_videos(args.video, language=args.language, audience=audience, output_root=args.output_root, profile=args.profile,
                           play=args.play and not args.no_play, force=args.force, concat_only=args.concat_only,
                           resolution=args.resolution, fps=args.fps, jobs=args.jobs, log_output=args.log_output, chapter_scenes=args.chapter)
    except KeyboardInterrupt:
        print("Render cancelled; completed segments and chapters can be reused.", flush=True)
        return 130
    except (RuntimeError, ValueError, FileNotFoundError, OSError, subprocess.CalledProcessError) as error:
        print(str(error), file=sys.stderr, flush=True)
        return getattr(error, "returncode", 1) or 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
