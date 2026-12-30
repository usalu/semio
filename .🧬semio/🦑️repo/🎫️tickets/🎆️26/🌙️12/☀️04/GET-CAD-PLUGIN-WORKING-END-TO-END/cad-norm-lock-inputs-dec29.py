"""🔍 Compare the Norm declarations visible to live and staged Hub lock resolution."""
import json
import runpy
import sys
import tomllib
from pathlib import Path


def snapshot(root):
    audit = runpy.run_path(str(Path(__file__).with_name("cad-lock-edges-dec29.py")))
    manifest = audit["manifest"]
    inspected = set()

    def remember(path):
        inspected.add(path)
        return manifest(path)

    audit["inspect"].__globals__["manifest"] = remember
    report = audit["inspect"](root / "🌎️hub")
    return audit, inspected, report


def declarations(audit, file):
    manifest = audit["manifest"]
    data = manifest(file)
    owner = audit["workspace"](file)
    workspace = manifest(owner).get("workspace", {}).get("dependencies", {})
    scopes = {"manifest": data}
    scopes.update({f"target {name}": item for name, item in data.get("target", {}).items()})
    result = {}
    kinds = ("dependencies", "dev-dependencies", "build-dependencies")
    for scope, table in scopes.items():
        for kind in kinds:
            for alias, raw in table.get(kind, {}).items():
                entry = {"version": raw} if isinstance(raw, str) else dict(raw)
                if entry.pop("workspace", False):
                    inherited = workspace.get(alias, {})
                    if isinstance(inherited, str):
                        inherited = {"version": inherited}
                    entry = inherited | entry
                result[(scope, kind, alias)] = entry
    for alias, raw in data.get("workspace", {}).get("dependencies", {}).items():
        result[("workspace", "dependencies", alias)] = {"version": raw} if isinstance(raw, str) else raw
    for kind in ("patch", "replace"):
        if kind in data:
            result[("manifest", kind, "*")] = data[kind]
    return result


def compare(live, staged):
    la, lf, lr = snapshot(live)
    sa, sf, sr = snapshot(staged)
    candidates = {p.relative_to(live) for p in lf} | {p.relative_to(staged) for p in sf}
    categories = ("path", "registry", "git", "resolver-override", "membership",
                  "features", "package-identity")
    changed = {category: [] for category in categories}
    lock = la["manifest"](live / "🌎️hub/Cargo.lock")["package"]
    versions = {}
    for entry in lock:
        if entry.get("source", "").startswith("registry+"):
            versions.setdefault(entry["name"], []).append(entry["version"])

    for path in sorted(candidates):
        if path.name != "Cargo.toml":
            continue
        a, b = live / path, staged / path
        available = a.is_file(), b.is_file()
        if not any(available):
            continue
        owner = la["manifest"](a) if available[0] else sa["manifest"](b)
        name = owner.get("package", {}).get("name", "")
        if "norm" not in name and "📕️norm" not in path.parts and path != Path("🌎️hub/Cargo.toml"):
            continue
        current = declarations(la, a) if available[0] else {}
        baseline = declarations(sa, b) if available[1] else {}
        for key in sorted(current.keys() | baseline.keys()):
            old, new = baseline.get(key), current.get(key)
            if old == new:
                continue
            entries = [item for item in (old, new) if item is not None]
            category = "registry"
            if key[1] in ("patch", "replace"):
                category = "resolver-override"
            elif all("path" in item for item in entries):
                category = "path"
            elif all("path" in item or "git" in item for item in entries):
                category = "git"
            record = {"manifest": str(path), "package": name, "scope": key,
                      "old": old, "new": new}
            if category == "registry":
                record["pinned"] = {item.get("package", key[2]): versions.get(item.get("package", key[2]), [])
                                    for item in entries if "path" not in item and "git" not in item}
            changed[category].append(record)
        live_root, staged_root = (la["manifest"](a) if available[0] else {},
                                  sa["manifest"](b) if available[1] else {})
        for key in sorted(live_root.get("features", {}).keys() | staged_root.get("features", {}).keys()):
            old = staged_root.get("features", {}).get(key)
            new = live_root.get("features", {}).get(key)
            if old != new:
                changed["features"].append({"manifest": str(path), "field": key, "old": old, "new": new})
        for key in ("name", "version", "workspace", "links"):
            old = staged_root.get("package", {}).get(key)
            new = live_root.get("package", {}).get(key)
            if old != new:
                changed["package-identity"].append({"manifest": str(path), "field": key,
                                                   "old": old, "new": new})
        for key in ("members", "exclude", "resolver"):
            old = staged_root.get("workspace", {}).get(key)
            new = live_root.get("workspace", {}).get(key)
            if old != new:
                if isinstance(old, list) and isinstance(new, list):
                    old, new = sorted(set(old) - set(new)), sorted(set(new) - set(old))
                changed["membership"].append({"manifest": str(path), "field": key, "old": old, "new": new})

    return {"live": lr["counts"], "staged": sr["counts"],
            "counts": {kind: len(entries) for kind, entries in changed.items()},
            "changes": changed}


if __name__ == "__main__":
    live, overlay, dest = map(Path, sys.argv[1:])
    report = compare(live.resolve(), overlay.resolve())
    with dest.open("x") as handle:
        json.dump(report, handle, ensure_ascii=False, indent=2)
        handle.write("\n")
    print(json.dumps({key: report[key] for key in ("live", "staged", "counts")}))
    for kind in ("registry", "git", "resolver-override"):
        for entry in report["changes"][kind]:
            print(kind, json.dumps(entry, ensure_ascii=False))
