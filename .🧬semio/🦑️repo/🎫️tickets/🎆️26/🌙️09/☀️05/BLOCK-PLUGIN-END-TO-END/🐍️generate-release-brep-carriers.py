"""🧊️ Generate the release carrier fixtures after the active builds finish."""

import argparse
from pathlib import Path
import runpy
import subprocess


def main():
    """🧰 Generate three independent native carriers on the existing compiler lane."""
    parser = argparse.ArgumentParser(description=__doc__)
    editor = parser.add_mutually_exclusive_group(required=True)
    editor.add_argument("--editor-run")
    editor.add_argument("--verify-editor", action="store_true")
    editor.add_argument("--native-fixtures-only", action="store_true")
    parser.add_argument("--block-run")
    parser.add_argument("--puzzle-run")
    args = parser.parse_args()
    if not args.native_fixtures_only and not args.block_run:
        parser.error("--block-run is required unless generating the independent native fixtures")
    ticket = Path(__file__).parent
    verify = runpy.run_path(str(ticket / "🐍️verify-next-block-release.py"))
    handoff = runpy.run_path(str(ticket / "🐍️verify-release-puzzle-handoffs.py"))
    runs = [
        handoff["run_receipt"](identifier)
        for identifier in (args.editor_run, args.block_run, args.puzzle_run)
        if identifier is not None
    ]
    print(f"Waiting for release prerequisites: {[run.parent.name for run in runs]}", flush=True)
    verify["wait_for_builds"](runs, 10800)
    script = ticket / "🐍️verify-native-brep-source.py"
    modes = ("browser-fixture", "periodic-browser-fixture", "sphere-browser-fixture")
    for mode in (("publication", *modes) if args.verify_editor else modes):
        print(f"Running native BRep mode {mode}", flush=True)
        subprocess.run(["repo", "tools", "exec", "--light", "python", "--", "-B", str(script), mode], check=True)


if __name__ == "__main__":
    main()
