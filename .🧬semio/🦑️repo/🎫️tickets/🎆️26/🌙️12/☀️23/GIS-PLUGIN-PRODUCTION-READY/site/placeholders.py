"""📦️ Writes an empty crate for every path dependency of the frozen copy that has no manifest, so that Cargo can resolve the workspace; none of them is ever linked into gis. Usage: python3 placeholders.py <copy>"""
import os, sys
from pip._vendor import tomli
copy, count = os.path.expanduser(sys.argv[1]), 0
def tables(data):
    for key, value in data.items():
        if key in ("dependencies", "dev-dependencies", "build-dependencies") and isinstance(value, dict):
            yield value
        elif key in ("workspace", "target") or isinstance(value, dict) and any(isinstance(inner, dict) for inner in value.values()) and key not in ("package", "profile"):
            yield from tables(value)
for folder, names, files in os.walk(copy):
    names[:] = [name for name in names if name not in ("node_modules", "target", ".deps", ".cache", "🗑️generated")]
    if "Cargo.toml" not in files:
        continue
    try:
        data = tomli.loads(open(os.path.join(folder, "Cargo.toml"), encoding="utf8").read())
    except tomli.TOMLDecodeError as error:
        print("unreadable", folder, error)
        continue
    for table in tables(data):
        for name, spec in table.items():
            if not isinstance(spec, dict) or "path" not in spec:
                continue
            crate = os.path.normpath(os.path.join(folder, spec["path"]))
            if os.path.exists(os.path.join(crate, "Cargo.toml")):
                continue
            os.makedirs(crate, exist_ok=True)
            features = "".join(f'{feature} = []\n' for feature in spec.get("features", []))
            open(os.path.join(crate, "Cargo.toml"), "w").write(f'[package]\nname = "{spec.get("package", name)}"\nversion = "0.1.0"\nedition = "2021"\n\n[lib]\npath = "lib.rs"\n' + (f"\n[features]\n{features}" if features else ""))
            open(os.path.join(crate, "lib.rs"), "w").close()
            count += 1
            print(os.path.relpath(crate, copy))
print("placeholders:", count)
