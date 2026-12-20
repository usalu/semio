from pathlib import Path
import sys, tomllib
base, manifest, owner = map(Path, sys.argv[1:])
read = lambda file: tomllib.loads(file.read_text(encoding="utf-8"))
command = read(base / manifest)
name = read(base / owner)["package"]["name"]
spec = command["dependencies"].get("machine_state", {})
row = next(item for item in read(base / "Cargo.lock")["package"] if item["name"] == command["package"]["name"])
check = [spec.get("package") == name, ((base / manifest).parent / spec.get("path", "") / "Cargo.toml").resolve() == (base / owner).resolve(), row["dependencies"].count(name) == 1]
print(dict(zip(["directAlias", "physicalOwner", "oneLockedEdge"], check)))
sys.exit(not all(check))
