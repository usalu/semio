"""🧱️ Stacks the raster patches onto copies of current live files. See landing-order-2026-12-27.md."""
import argparse, hashlib, json, pathlib, shutil, subprocess, sys
import land

TICKET = pathlib.Path(__file__).resolve().parent
REPO = TICKET.parents[6]
OUT = pathlib.Path.home() / "raster-integrated"
BASE = [
    "port-rust-core.patch",
    "features-a-2026-12-27.patch",
    "features-c-2026-12-27.patch",
    "features-d-2026-12-27.r2.patch",
    "features-b-2026-12-27.r2.patch",
    "port-ui-2026-12-27.r2.patch",
]
# The candidate is the stack without eyedropper, layer effects and brush; `--eyedropper` swaps in its variant of the fixups.
STACK = BASE + ["stack-fixups-2026-12-27.patch", "mask-inverse.patch"]
# Crate dependencies the stack uses but no manifest declared; applied last, `stack-deps` follows either candidate.
DEPS = "stack-deps-2026-12-27.patch"
EYEDROPPER = BASE + ["features-eyedropper-2026-12-27.patch", "stack-fixups-eyedropper-2026-12-27.patch", "mask-inverse.patch"]
# Candidate 2 (`--candidate2`): the candidate, layer effects, the eyedropper rebased on them, the UI tests and follow-up, then its counts.
CANDIDATE2 = STACK + [
    "features-style-2026-12-27.r2.patch",
    "features-eyedropper-2026-12-27.r2.patch",
    "port-ui-tests-2026-12-27.r2.patch",
    "port-ui-follow-2026-12-27.r3.patch",
    "stack-fixups-candidate2-2026-12-27.patch",
    DEPS,
]
# Candidate 3 (`--candidate3`): candidate 2, the asset-backed lookup table, brush dynamics merged onto both, engine tiles, the UI memory follow-up, its counts.
CANDIDATE3 = CANDIDATE2 + [
    "features-lut-2026-12-27.r2.patch",
    "features-brush-candidate3-2026-12-27.patch",
    "pixels-brush-tip-crate-2026-12-27.patch",
    "engine-tiles-candidate3-2026-12-27.patch",
    "port-ui-memory.patch",
    "stack-fixups-candidate3-2026-12-27.patch",
]
SPLIT = "editor-store-preparation-crate-2026-12-27.patch"
LOCKS = "stack-locks-2026-12-27.patch"
TESTS = "test-target-splits-2026-12-27.patch"
LOCKS3 = "stack-locks-candidate3-2026-12-27.patch"
LAST = "port-rust-d2.patch"
LAST2 = "port-rust-d2.r2.patch"


def touched(patch):
    lines = patch.read_text(encoding="utf-8").splitlines()
    paths = []
    for old, new in zip(lines, lines[1:]):
        if old.startswith("--- ") and new.startswith("+++ "):
            for side in (old, new):
                name = side[4:].split("\t")[0]
                if name != "/dev/null":
                    paths.append(name.split("/", 1)[1])
    return sorted(set(paths))


def apply(patch, tree):
    result = subprocess.run(
        ["patch", "-p1", "-F0", "-E", "--no-backup-if-mismatch", "--batch", "--forward", "-i", str(patch)],
        cwd=tree, capture_output=True, text=True,
    )
    return result.returncode, result.stdout + result.stderr


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--with", dest="extra", action="append", default=[], metavar="PATCH[@AFTER]",
                        help="add a ticket patch, optionally after the named stack entry (default: before d2)")
    parser.add_argument("--candidate3", action="store_true", help="the third candidate")
    parser.add_argument("--candidate2", action="store_true", help="the second candidate")
    parser.add_argument("--eyedropper", action="store_true", help="add the eyedropper patch")
    parser.add_argument("--no-d2", action="store_true")
    parser.add_argument("--out", type=pathlib.Path, default=OUT)
    parser.add_argument("--base", type=pathlib.Path, help="a snapshot read before live, for a frozen base")
    parser.add_argument("--base-list", type=pathlib.Path, help="the `NAME.sha256` of that snapshot; files it lists as absent stay absent")
    args = parser.parse_args()
    rows = [line.split(" ", 2) for line in args.base_list.read_text(encoding="utf-8").splitlines()] if args.base_list else []
    args.base_files = {path for before, _, path in rows if before == "-"}
    stack = list(CANDIDATE3 if args.candidate3 else CANDIDATE2 if args.candidate2 else (EYEDROPPER if args.eyedropper else STACK) + [DEPS])
    for spec in args.extra:
        name, _, after = spec.partition("@")
        stack.insert(stack.index(after) + 1 if after else len(stack), name)
    if args.candidate2 or args.candidate3:
        stack += [SPLIT, TESTS, LOCKS] + ([LOCKS3] if args.candidate3 else [])
    if not args.no_d2:
        stack.append(LAST2 if args.candidate2 or args.candidate3 else LAST)
    missing = [name for name in stack if not (TICKET / name).is_file()]
    if missing:
        sys.exit(f"missing patches: {missing}")
    base, new = args.out / "base", args.out / "new"
    for tree in (base, new):
        shutil.rmtree(tree, ignore_errors=True)
        tree.mkdir(parents=True)
    paths = sorted({path for name in stack for path in touched(TICKET / name)})
    for path in paths:
        source = args.base / path if args.base and (args.base / path).exists() else REPO / path
        if args.base and path in args.base_files and not (args.base / path).is_file():
            continue
        if source.is_file():
            for tree in (base, new):
                (tree / path).parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(source, tree / path)
    manifest = {"files": paths, "patches": []}
    for name in stack:
        code, output = apply(TICKET / name, new)
        digest = hashlib.sha256((TICKET / name).read_bytes()).hexdigest()
        manifest["patches"].append({"patch": name, "sha256": digest, "files": len(touched(TICKET / name)), "applied": code == 0})
        print(f"{'ok  ' if code == 0 else 'FAIL'} {digest}  {name}")
        if code != 0:
            print(output)
            break
    for lockfile in (args.out / "new").rglob("Cargo.lock"):
        lockfile.write_bytes(land.canonical(lockfile.read_bytes()))
    (args.out / "manifest.json").write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    checks(new, paths)
    sys.exit(0 if all(entry["applied"] for entry in manifest["patches"]) else 1)


def checks(tree, paths):
    failed = []
    for path in paths:
        file = tree / path
        if not file.is_file():
            continue
        if file.suffix == ".json":
            try:
                json.loads(file.read_text(encoding="utf-8"))
            except ValueError as error:
                failed.append(f"{path}: {error}")
        elif file.suffix == ".rs" and shutil.which("rustfmt"):
            result = subprocess.run(["rustfmt", "--edition", "2021", "--emit", "stdout"],
                                    input=file.read_bytes(), capture_output=True, cwd=REPO)
            if result.returncode != 0:
                failed.append(f"{path}: {result.stderr.decode()[:300]}")
    print(f"{len(paths)} files, {len(failed)} parse failures")
    for line in failed:
        print(line)


if __name__ == "__main__":
    main()
