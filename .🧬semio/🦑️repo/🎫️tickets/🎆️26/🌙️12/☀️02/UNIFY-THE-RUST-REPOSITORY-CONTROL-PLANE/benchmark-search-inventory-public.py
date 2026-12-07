"""🔎 Compare retained Rust Repo actors on ignored and source-heavy directory inventories."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import statistics
import subprocess
import tempfile
import time

TICKET = Path(__file__).resolve().parent
GENERATED = TICKET / "🗑️generated"
BASE = GENERATED / "cs/resident-direct-75eed279b92f/repo"
NEEDLE = "Quasarlattice9187"


def create(root, ignored_count):
    (root / ".🧬semio/🦑️repo").mkdir(parents=True)
    (root / "📋️project.json").write_text("{}")
    (root / "package.json").write_text('{"workspaces":[]}')
    (root / ".gitignore").write_text("private/\n!private/retained/keeper.ts\nunits/\n")
    for group in range(48):
        parent = root / "domains" / f"topic{group:02}"
        for index in range(96):
            path = parent / f"case{index:02}" / "layers"
            path.mkdir(parents=True)
            (path / "description.md").write_text("# Standards evidence\n")
            if index % 8 == 0:
                (path / "model.ts").write_text("export const model = 4;\n")
    visible = root / "domains/topic00/case03/layers"
    (visible / f"{NEEDLE}.ts").write_text("export const visible = 1;\n")
    (visible / "model.ts").write_text(f"export function {NEEDLE}Definition(): number {{ return 2; }}\n")
    excluded = root / "private/retained"
    excluded.mkdir(parents=True)
    (excluded / "keeper.ts").write_text(f"export const {NEEDLE}Keeper = 1;\n")
    (excluded / f"{NEEDLE}Ignored.ts").write_text("export const excluded = 1;\n")
    for i in range(ignored_count):
        unrelated = root / "units" / f"subtree{i % 32:02}" / f"item{i:05}" / "layers"
        unrelated.mkdir(parents=True)
        (unrelated / f"{NEEDLE}Ignored.ts").write_text("export const excluded = 1;\n")


def profile_rows(stderr):
    for line in stderr.decode("utf-8", "replace").splitlines():
        if line.startswith("{") and '"rows"' in line:
            rows = json.loads(line).get("rows", [])
            phases = {row["phase"]: row["duration"] for row in rows
                      if row["phase"] in ("tree.paths", "tree.source", "tree.assemble", "tree.search")}
            if phases:
                return phases
    return {}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("candidate", nargs="?", type=Path)
    parser.add_argument("--reference", default=BASE, type=Path)
    parser.add_argument("--tag", default="paired")
    config = parser.parse_args()
    actors = {"baseline": config.reference.resolve()}
    if config.candidate:
        actors["candidate"] = config.candidate.resolve()
    assert hashlib.file_digest(BASE.open("rb"), "sha256").hexdigest().startswith("75eed279")
    target = GENERATED / "routes" / f"search-inventory-public-{config.tag}.json"
    receipts = []
    for fixture, ignored_count in (("visible-standards", 48), ("mixed-checkout", 2048)):
        with tempfile.TemporaryDirectory(prefix="search-", dir=GENERATED) as directory:
            root = Path(directory)
            create(root, ignored_count)
            for verb, arguments, required in [
                ("search-fuzzy", ("--lang=en", "--json", "search", "Quasarlatice9187"), b"Quasarlattice9187.ts"),
                ("query-definition", ("--lang=de", "query", NEEDLE + "Definition"), b"Quasarlattice9187Definition"),
                ("scoped", ("--lang=en", "--json", "tree", "monorepo", "--scope", "domains/topic00", NEEDLE), b"Quasarlattice9187.ts"),
                ("unignored", ("--lang=en", "--json", "tree", "monorepo", "--scope", "private", "--only-file"), b"keeper.ts"),
            ]:
                prior = None
                measurements = {name: [] for name in actors}
                for round_number in range(-1, 7):
                    names = list(actors)[::1 if round_number % 2 == 0 else -1]
                    for name in names:
                        started = time.monotonic_ns()
                        result = subprocess.run([actors[name], "--repo", root, *arguments], cwd=root,
                                                env={**os.environ, "SEMIO_REPO_PROFILE": "json"}, capture_output=True, timeout=90, check=True)
                        elapsed = (time.monotonic_ns() - started) / 1e6
                        assert required.lower() in result.stdout.lower(), (verb, result.stdout[:1500])
                        assert b"ignored.ts" not in result.stdout.lower(), (verb, result.stdout[:1500])
                        if prior is None:
                            prior = result.stdout
                        assert prior == result.stdout, (fixture, verb, name)
                        if round_number >= 0:
                            measurements[name].append({"elapsedMs": elapsed, "phases": profile_rows(result.stderr)})
                receipts.append({"fixture": fixture, "ignoredLeaves": ignored_count, "case": verb,
                                 "stdoutSha256": hashlib.sha256(prior).hexdigest(), "stdoutBytes": len(prior),
                                 "samples": measurements, "medianMs": {name: statistics.median(x["elapsedMs"] for x in rows) for name, rows in measurements.items()}})
    target.write_text(json.dumps({"actors": {name: {"path": str(path), "sha256": hashlib.file_digest(path.open("rb"), "sha256").hexdigest()} for name, path in actors.items()}, "receipts": receipts}, indent=2))
    print(target)
    for row in receipts:
        print(row["fixture"], row["case"], row["medianMs"])


if __name__ == "__main__":
    main()
