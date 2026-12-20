"""Report custody of the actual failed CLI library's release dependencies without compiling."""

import argparse
from hashlib import sha256
import json
from pathlib import Path
import re
import tomllib

CLI = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli")
MANIFEST = CLI / "📦️packages/🦀️rust/Cargo.toml"
SERVE = CLI.parent / "📚️library/🏗️build/🛰️serve/⌨️command/🦀️.rs"
QUALIFIED = re.compile(r"[0-9a-f]{64}")
ARTIFACT = '{"reason":"compiler-artifact"'
METADATA = {".rmeta": ".semio-deps", ".dylib": ".semio-iface"}


def read_options(root):
    package = tomllib.loads((root / MANIFEST).read_text())
    target = package["target"]["cfg(unix)"]["dependencies"]
    return {alias: row.get("package", alias).replace("-", "_") for alias, row in
            (package["dependencies"] | target).items()}


def messages(path, marker):
    decoder = json.JSONDecoder()
    with path.open() as stream:
        for line in stream:
            start = line.find(marker)
            if start >= 0:
                yield decoder.raw_decode(line[start:])[0]


def show_failed_release(args):
    toolchain_rows = set()
    seen = {}
    release = {}
    for row in messages(args.log, ARTIFACT):
        target = row["target"]
        name = target["name"]
        paths = {Path(path) for path in row["filenames"] if Path(path).suffix in METADATA}
        if paths:
            seen.setdefault(name, set()).update(paths)
            if row["profile"]["opt_level"] == "3":
                release.setdefault(name, set()).update(paths)

    old_specs = read_options(args.old)
    new_specs = read_options(args.cut)
    assert all(new_specs.get(alias) == name for alias, name in old_specs.items())
    print(f"Direct Darwin deps: {len(old_specs)} old, {len(new_specs)} corrected.")
    print("New authored deps:", ", ".join(sorted(set(new_specs) - set(old_specs))))
    assert all(len(release[name]) == 1 for name in old_specs.values())
    direct = {name: next(iter(release[name])) for name in old_specs.values()}
    duplicates = sorted(name for name in direct if len(seen[name]) > 1)
    print(f"Unique target-profile direct artifact rows: {len(direct)}; also built in another profile: {', '.join(duplicates)}.")
    assert all(path.is_relative_to(args.lane) for path in direct.values())

    keys = {}
    with args.telemetry.open() as stream:
        for line in stream:
            row = json.loads(line)
            if row.get("kind") in {"hit", "publish"} and row.get("crate") in direct:
                key = row["key"]
                assert QUALIFIED.fullmatch(key)
                keys.setdefault(row["crate"], set()).add(key)
    root = args.telemetry.parent.parent
    complete = {}
    for name, candidates in keys.items():
        for key in candidates:
            entry = root / "e" / key[:2] / key
            for path in sorted(entry.glob("*.json"))[-16:]:
                unit = json.loads(path.read_bytes())
                if (unit["key"], unit["crate"], unit["version"]) != (key, name, 1):
                    continue
                suffix = direct[name].suffix
                output = f"lib{name}@@semio-extra@@{suffix}"
                names = {row["name"] for row in unit["outputs"]}
                if {output, output + METADATA[suffix]} <= names:
                    complete.setdefault(name, set()).add(key)
                    toolchain_rows.add(unit["retention"]["toolchain"])
    available = {name for name, path in direct.items()
                 if path.is_file() and Path(str(path) + METADATA[path.suffix]).is_file()}
    print(f"Labeled complete unit receipts: {len(complete)}/{len(direct)}; "
          f"one candidate key each: {sum(len(v) == 1 for v in complete.values())}; "
          f"toolchain identities: {len(toolchain_rows)}.")
    print(f"Physical direct artifact and interface pairs in failed lane: {len(available)}/{len(direct)}.")
    for label, root in (("Former failure", args.old), ("Corrected cut", args.cut), ("Live", Path.cwd())):
        path = root / SERVE
        if not path.is_file():
            print(f"{label} serve source unavailable at {path}.")
            continue
        data = path.read_bytes()
        lifetime = b"let start = version::start_directory(&env);" in data
        print(f"{label} serve SHA-256 {sha256(data).hexdigest()}, owner binding {lifetime}.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("log", "telemetry", "lane", "old", "cut"):
        parser.add_argument(name, type=Path)
    show_failed_release(parser.parse_args())
