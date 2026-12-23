#!/usr/bin/env python3
"""📦️ Fills the crates that manifests of the playground copy name but the copy lacks, from the live tree. A crate that live names but has not written yet gets an empty manifest, only so that the lock of the whole workspace resolves; the component never builds it. Usage (repo root): python3 -I <this file> [copy]"""
import os, re, shutil, sys

live = os.getcwd()
copy = os.path.abspath(sys.argv[1] if len(sys.argv) > 1 else os.path.expanduser("~/.rb/pg"))
filled, open_points = set(), set()
while True:
    added = 0
    for base in ("", "🧰️framework", "✏️s", "🌎️hub"):
        for directory, names, files in os.walk(os.path.join(copy, base)):
            names[:] = [name for name in names if base and name not in ("node_modules", "target", "🗑️generated", ".cache")]
            if "Cargo.toml" not in files:
                continue
            with open(os.path.join(directory, "Cargo.toml"), encoding="utf8") as handle:
                text = handle.read()
            for name_, path in re.findall(r'^([\w-]*)[^#\n]*\bpath\s*=\s*"([^"]+)"[^\n]*$', text, re.M):
                target = os.path.normpath(os.path.join(directory, path))
                if path.endswith(".rs") or os.path.exists(os.path.join(target, "Cargo.toml")):
                    continue
                crate = os.path.relpath(target, copy)
                crate = crate.split("/📦️packages/")[0]
                if not os.path.isdir(os.path.join(live, crate)):
                    if name_.startswith("semio"):
                        os.makedirs(target, exist_ok=True)
                        with open(os.path.join(target, "Cargo.toml"), "w", encoding="utf8") as handle:
                            handle.write(f'[package]\nname = "{name_}"\nversion = "0.1.0"\nedition = "2021"\n\n[lib]\npath = "lib.rs"\n')
                        open(os.path.join(target, "lib.rs"), "w").close()
                        open_points.add(os.path.relpath(target, copy))
                        added += 1
                    continue
                for source, inner, sources in os.walk(os.path.join(live, crate)):
                    inner[:] = [name for name in inner if name not in ("node_modules", "target", "🗑️generated")]
                    for name in sources:
                        relative = os.path.relpath(os.path.join(source, name), live)
                        if not os.path.lexists(os.path.join(copy, relative)):
                            os.makedirs(os.path.dirname(os.path.join(copy, relative)), exist_ok=True)
                            shutil.copy2(os.path.join(live, relative), os.path.join(copy, relative))
                            filled.add(crate)
                            added += 1
    if not added:
        break
print(f"crates filled: {len(filled)}")
for crate in sorted(filled):
    print("  " + crate)
for path in sorted(open_points):
    print("empty manifest written (missing in live): " + path)
