#!/usr/bin/env python3
"""⚖️ The crates of CAD, BREP, the infinite world and the renderer shell above a share of a source limit, as `repo limits` measures them (no compile).

Usage: crate-sizes.py [--above 0.9] [folder...]. A crate is listed once per limit with its worst compile unit; `(test)` marks a test unit."""
import json, subprocess, sys
from pathlib import Path

ROOT = next(parent for parent in Path(__file__).resolve().parents if (parent / "AGENTS.md").is_file())
FOLDERS = ["✏️s/🔌️plugins/📐️cad", "🧰️framework/🔨️modules/🧊️3d/📐️brep", "🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer"]
KINDS = {"source-bytes": "bytes", "source-files": "files", "crate": "lines"}


def pages(folders):
    page, total = 1, 1
    while page <= total:
        run = subprocess.run(["repo", "limits", *folders, "--json", "--language", "en", "--page", str(page)], cwd=ROOT, capture_output=True, text=True, encoding="utf-8")
        if run.returncode not in (0, 1):
            sys.exit(run.stderr)
        report = json.loads(run.stdout)
        total, page = report.get("pages", 1), page + 1
        yield report


def main():
    arguments, above = sys.argv[1:], 0.9
    if "--above" in arguments:
        at = arguments.index("--above")
        above = float(arguments[at + 1])
        del arguments[at:at + 2]
    worst = {}
    for report in pages(arguments or FOLDERS):
        for row in report["rows"]:
            if row.get("kind") in KINDS:
                key = (row["subject"], row["kind"])
                if key not in worst or row["value"] > worst[key]["value"]:
                    worst[key] = row
    for (subject, kind), row in sorted(worst.items(), key=lambda item: -item[1]["basisPoints"]):
        if row["basisPoints"] > above * 10000:
            unit = row.get("detail", {}).get("unit", "")
            print(f"{row['basisPoints'] / 100:6.1f} %  {row['value']:7d} / {row['limit']:7d} {KINDS[kind]:5s}  {subject}{'  (test)' if '(test)' in unit or '/🧪️tests/' in unit else ''}")


if __name__ == "__main__":
    main()
