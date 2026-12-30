#!/usr/bin/env python3
"""🧱️ Turns the patch list of apply-all.sh into a `repo stage` changeset (stage.json + tree/); the live tree is only read.
Usage (from the repo root): python3 -I <this file> [--compile | --lib] <stage dir>
--compile keeps only what rustc reads (.rs, Cargo.toml, Cargo.lock, new include!d files; changed included files keep their live content)
--lib also drops the sources below 🧪️tests that no staged manifest names, and the *-tests packages: enough for `check --lib` only;, to fit the 512 entry limit; the stage dir must be short: below the ticket the staged paths exceed 256 characters"""
import hashlib, json, os, re, shutil, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.getcwd()
FOLDERS = {"3d": HERE, "2d": os.path.join(HERE, "..", "generation2d-next"), "flow": os.path.join(HERE, "..", "flow-extensions-next")}
MAX_ENTRIES, MAX_BYTES, MAX_PATH = 512, 32 * 1024 * 1024, 256


def sha(path):
    with open(path, "rb") as handle:
        return hashlib.sha256(handle.read()).hexdigest()


def patch_list():
    text = open(os.path.join(HERE, "apply-all.sh"), encoding="utf-8").read()
    body = re.search(r'^patches="\n(.*?)^"$', text, re.S | re.M).group(1)
    found = []
    for entry in body.split():
        folder, name = entry.split(":", 1)
        path = os.path.normpath(os.path.join(FOLDERS[folder], name.rstrip("?") + ".patch"))
        if os.path.isfile(path):
            found.append(path)
        elif not name.endswith("?"):
            sys.exit("missing patch: " + path)
    return found


def touched(patches):
    files = set()
    for patch in patches:
        old = None
        for line in open(patch, encoding="utf-8", errors="surrogateescape"):
            line = line.rstrip("\n")
            if line.startswith("--- "):
                old = line
                continue
            if line.startswith("+++ ") and old:
                for side in (old, line):
                    name = side[4:].split("\t")[0]
                    if name != "/dev/null":
                        files.add(name.split("/", 1)[1])
            old = None
    return sorted(files)


def compile_inputs(work, names):
    """🔎️ The staged non-Rust files an include!, include_str! or include_bytes! of the live or patched tree names."""
    others = [n for n in names if not n.endswith((".rs", "Cargo.toml", "Cargo.lock"))]
    grep = subprocess.run(["git", "grep", "-l", "-z", "--untracked", "-E", r"include(_str|_bytes)?!", "--", "✏️s/**/*.rs", "🧰️framework/**/*.rs", "🌎️hub/**/*.rs"], cwd=ROOT, capture_output=True)
    if grep.returncode > 1:
        sys.exit("git grep failed: " + grep.stderr.decode(errors="replace"))
    sources = set(grep.stdout.decode().split("\0")) | {n for n in names if n.endswith(".rs")}
    found = set()
    for source in filter(None, sources):
        path = os.path.join(work, source) if os.path.isfile(os.path.join(work, source)) else os.path.join(ROOT, source)
        if not os.path.isfile(path):
            continue
        text = open(path, encoding="utf-8", errors="replace").read()
        for call in re.finditer(r'include(?:_str|_bytes)?!\s*\(((?:[^()"]|"[^"]*"|\((?:[^()"]|"[^"]*")*\))*)\)', text):
            literals = re.findall(r'"([^"]*)"', call.group(1))
            if not literals:
                continue
            literal = literals[-1]
            relative = os.path.normpath(os.path.join(os.path.dirname(source), literal))
            manifest = "CARGO_MANIFEST_DIR" in call.group(1)
            tail = re.sub(r"^(?:/|\.\./|\./)+", "", literal)
            found.update(n for n in others if n == relative or manifest and n.endswith("/" + tail))
    return found


def packages(work, names):
    """📦️ Per owning Cargo workspace manifest, the packages of the staged Rust files and manifests (nearest ancestor crate, staged file first)."""
    def text(name):
        for path in (os.path.join(work, name), os.path.join(ROOT, name)):
            if os.path.isfile(path):
                with open(path, encoding="utf-8") as handle:
                    return handle.read()
        return None

    def workspace(manifest, body):
        declared = re.search(r'^\[package\][^\[]*?^workspace\s*=\s*"([^"]+)"', body, re.S | re.M)
        if declared:
            return os.path.normpath(os.path.join(os.path.dirname(manifest), declared.group(1), "Cargo.toml"))
        parts = manifest.split("/")[:-1]
        while True:
            candidate = "/".join(parts + ["Cargo.toml"])
            if re.search(r"^\[workspace\]", text(candidate) or "", re.M) or not parts:
                return candidate
            parts.pop()

    found, orphans = {}, []
    for name in (n for n in names if n.endswith((".rs", "Cargo.toml"))):
        parts = name.split("/")[:-1]
        while parts:
            for manifest in ("/".join(parts + ["📦️packages", "🦀️rust", "Cargo.toml"]), "/".join(parts + ["Cargo.toml"])):
                body = text(manifest)
                match = body and re.search(r'^\[package\][^\[]*?^name\s*=\s*"([^"]+)"', body, re.S | re.M)
                if match:
                    found.setdefault(workspace(manifest, body), set()).add(match.group(1))
                    break
            else:
                parts.pop()
                continue
            break
        else:
            orphans.append(name)
    return {k: sorted(v) for k, v in sorted(found.items())}, orphans


def main():
    if not os.path.isfile(os.path.join(ROOT, "Cargo.toml")) or not os.path.isdir(os.path.join(ROOT, "✏️s")):
        sys.exit("run from the repo root")
    arguments = [a for a in sys.argv[1:] if a not in ("--compile", "--lib")]
    lib_only = "--lib" in sys.argv[1:]
    compile_only = lib_only or "--compile" in sys.argv[1:]
    if len(arguments) != 1:
        sys.exit(__doc__)
    out = os.path.abspath(arguments[0])
    if os.path.commonpath([out, ROOT]) == ROOT and "🗑️generated" not in out.split(os.sep):
        sys.exit("a stage inside the repo must lie below 🗑️generated: " + out)
    patches, bases = patch_list(), {}
    files = touched(patches)
    with tempfile.TemporaryDirectory(prefix="stage-changeset.") as work:
        for name in files:
            live = os.path.join(ROOT, name)
            if os.path.isfile(live):
                os.makedirs(os.path.dirname(os.path.join(work, name)), exist_ok=True)
                shutil.copyfile(live, os.path.join(work, name))
                bases[name] = sha(os.path.join(work, name))
            else:
                bases[name] = None
        for number, patch in enumerate(patches, 1):
            run = subprocess.run(["patch", "-p1", "-f", "-F0", "--no-backup-if-mismatch", "-i", patch], cwd=work, capture_output=True, text=True)
            if run.returncode:
                sys.exit("patch %d of %d rejected: %s\n%s" % (number, len(patches), patch, run.stdout[-2000:] + run.stderr[-2000:]))
        emptied = set()
        for patch in patches:
            for line in open(patch, encoding="utf-8", errors="surrogateescape"):
                if line.startswith("+++ ") and ("\t1970-01-01" in line or "\t1969-12-31" in line or line.startswith("+++ /dev/null")):
                    emptied.add(line[4:].split("\t")[0].split("/", 1)[-1].strip())
        writes, deletes, size = [], [], 0
        for name in files:
            result = os.path.join(work, name)
            gone = not os.path.isfile(result) or (name in emptied and os.path.getsize(result) == 0)
            if gone:
                if bases[name] is not None:
                    deletes.append(name)
                else:
                    del bases[name]
            elif sha(result) == bases[name]:
                del bases[name]
            else:
                writes.append(name)
                size += os.path.getsize(result)
        dropped = 0
        if compile_only:
            keep = {n for n in compile_inputs(work, writes) if bases[n] is None}
            named = set()
            for manifest in (n for n in writes if n.endswith("Cargo.toml")):
                with open(os.path.join(work, manifest), encoding="utf-8") as handle:
                    named.update(os.path.normpath(os.path.join(os.path.dirname(manifest), p)) for p in re.findall(r'^path\s*=\s*"([^"]+\.rs)"', handle.read(), re.M))

            def wanted(n):
                if lib_only and "/🧪️tests/" in n and n not in named:
                    return False
                return n.endswith((".rs", "Cargo.toml", "Cargo.lock")) or n in keep
            for name in [n for n in writes + deletes if not wanted(n)]:
                del bases[name]
                dropped += 1
            writes, deletes = [n for n in writes if wanted(n)], [n for n in deletes if wanted(n)]
            size = sum(os.path.getsize(os.path.join(work, n)) for n in writes)
        moved = [n for n, b in bases.items() if (sha(os.path.join(ROOT, n)) if os.path.isfile(os.path.join(ROOT, n)) else None) != b]
        if moved:
            sys.exit("live files changed while staging, run again: " + ", ".join(moved[:5]))
        owners, orphans = packages(work, writes)
        if lib_only:
            owners = {k: v for k, v in ((k, [n for n in v if not n.endswith("-tests")]) for k, v in owners.items()) if v}
        shutil.rmtree(os.path.join(out, "tree"), ignore_errors=True)
        os.makedirs(os.path.join(out, "tree"))
        for name in writes:
            target = os.path.join(out, "tree", name)
            os.makedirs(os.path.dirname(target), exist_ok=True)
            shutil.copyfile(os.path.join(work, name), target)
    stage = {"version": 1, "id": "generation-next", "lane": "gen-next", "title": "Unapplied 3D, 2D and flow patch stack", "bases": bases, "deletes": deletes}
    with open(os.path.join(out, "stage.json"), "w", encoding="utf-8") as handle:
        json.dump(stage, handle, ensure_ascii=False, indent=1)
    with open(os.path.join(out, "packages.txt"), "w", encoding="utf-8") as handle:
        handle.writelines(manifest + " " + " ".join("-p " + n for n in group) + "\n" for manifest, group in owners.items())
    entries = len(writes) + len(deletes)
    refused = [n for n in bases if {"..", ".git", "node_modules", ".cache", "target"} & set(n.split("/"))]
    print(json.dumps({
        "stage": out, "patches": len(patches), "droppedNonCompile": dropped, "entries": entries, "modified": sum(1 for n in writes if bases[n]),
        "new": sum(1 for n in writes if not bases[n]), "deleted": len(deletes), "bytes": size,
        "manifests": sorted(n for n in bases if n.endswith("Cargo.toml")), "locks": sorted(n for n in bases if n.endswith("Cargo.lock")),
        "rust": sum(1 for n in bases if n.endswith(".rs")), "topFolders": sorted({n.split("/")[0] for n in bases}),
        "packages": {k: len(v) for k, v in owners.items()}, "withoutPackage": orphans, "longestRelativePath": max(map(len, bases), default=0), "longestStagedPath": max((len(os.path.join(out, "tree", n)) for n in writes), default=0),
        "overLimit": {"entries": entries > MAX_ENTRIES, "bytes": size > MAX_BYTES, "path": any(len(os.path.join(out, "tree", n)) > MAX_PATH for n in bases), "refusedSegments": refused},
    }, ensure_ascii=False, indent=1))


main()
