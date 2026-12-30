#!/usr/bin/env python3
"""🔒️ Dry-run the recorded snapshot and JSON dependency reconciliation."""
import hashlib
import json
import re
from pathlib import Path
import tomllib

ROOT = Path.cwd()
TICKET = Path(__file__).resolve().parent
PLAN = TICKET / "🗑️generated/media-leaf-lock-plan.json"
REPORT = TICKET / "🗑️generated/lock-dry-run.json"
EXCLUDED = "✏️s/🔌️plugins/🗒️note/🏭️bridge/Cargo.lock"
SNAP = "semio-os-store-snapshot-receiving"
REGISTRY = "semio-os-store-codec-registry"
CORE = "semio-framework-pack-json-core"
CONTROL = "semio-framework-value-control-contract"


def digest(data):
    return hashlib.sha256(data).hexdigest()


def parsed(text):
    packages = tomllib.loads(text)["package"]
    result = {}
    for package in packages:
        key = (package["name"], package["version"], package.get("source", ""))
        if key in result:
            raise ValueError(f"duplicate package identity: {key}")
        result[key] = package
    return result


def named(sections, name):
    token = f'\nname = "{name}"\n'
    found = [i for i, part in enumerate(sections) if token in part]
    if len(found) != 1:
        raise ValueError(f"expected one {name} row; found {len(found)}")
    return found[0]


def add_edge(section, name):
    line = f' "{name}",\n'
    if line in section:
        raise ValueError(f"edge already exists: {name}")
    prefix, sep, rest = section.partition("dependencies = [\n")
    if not sep:
        raise ValueError("missing dependency list")
    body, sep, tail = rest.partition("]\n")
    if not sep:
        raise ValueError("unterminated dependency list")
    lines = body.splitlines(keepends=True)
    index = next((i for i, existing in enumerate(lines) if existing > line), len(lines))
    lines.insert(index, line)
    return prefix + "dependencies = [\n" + "".join(lines) + "]\n" + tail


def add_row(sections, row):
    if not row.startswith("[[package]]\n"):
        raise ValueError("bad candidate row")
    value = row[len("[[package]]"):].rstrip("\n") + "\n\n"
    package = tomllib.loads("[[package]]" + value)["package"][0]
    identity = (package["name"], package["version"], package.get("source", ""))
    for part in sections[1:]:
        name = part.split('\nname = "', 1)[1].split('"', 1)[0]
        if name == package["name"]:
            raise ValueError(f"candidate name already present: {name}")
    index = next((i for i, part in enumerate(sections[1:], 1) if part.split('\nname = "', 1)[1].split('"', 1)[0] > package["name"]), len(sections))
    sections.insert(index, value)
    return identity


def main():
    plan = json.loads(PLAN.read_text())
    targets = {}
    for kind, group in (("snapshot", plan["snapshotReceiving"]), ("json", plan["jsonCoreControlContract"])):
        for entry in group["locks"]:
            targets.setdefault(entry["path"], {})[kind] = entry
    results = []
    for relative, actions in sorted(targets.items()):
        if relative == EXCLUDED:
            results.append({"path": relative, "status": "excluded"})
            continue
        try:
            data = (ROOT / relative).read_bytes()
            eol = "\r\n" if b"\r\n" in data else "\n"
            if eol == "\r\n" and data.count(b"\n") != data.count(b"\r\n"):
                raise ValueError("mixed line endings")
            text = data.decode("utf-8").replace("\r\n", "\n")
            sections = text.split("[[package]]")
            before = parsed(text)
            original_sections = list(sections)
            expected_rows = set()
            expected_edges = {}
            for kind, entry in actions.items():
                if digest(data) != entry["sha256"]:
                    raise ValueError(f"{kind} file digest changed")
                package = REGISTRY if kind == "snapshot" else CORE
                hash_key = "registry_row_sha256" if kind == "snapshot" else "core_row_sha256"
                index = named(sections, package)
                if digest(sections[index].replace("\n", eol).encode()) != entry[hash_key]:
                    raise ValueError(f"{package} row digest changed")
                dependency = SNAP if kind == "snapshot" else CONTROL
                sections[index] = add_edge(sections[index], dependency)
                expected_edges[package] = dependency
                if kind == "snapshot":
                    if not entry["registryEdgeMissing"] or not entry["receiverRowMissing"]:
                        raise ValueError("partial snapshot discrepancy requires review")
                    template = plan["snapshotReceiving"]["packageRows"]["root" if relative == "Cargo.lock" else "dependentWorkspace"]
                    expected_rows.add(add_row(sections, template))
                    for extra in entry.get("requiredAdditionalRows", []):
                        if "row" not in extra:
                            raise ValueError(f"unresolved extra row: {extra}")
                        expected_rows.add(add_row(sections, extra["row"]))
                elif not entry["targetPackageExists"] or entry["targetPackageCount"] != 1:
                    raise ValueError("control contract target is missing or ambiguous")
            candidate = "[[package]]".join(sections)
            after = parsed(candidate)
            if set(after) - set(before) != expected_rows or set(before) - set(after):
                raise ValueError("unexpected added or removed package rows")
            for key, old in before.items():
                new = after[key]
                if old == new:
                    continue
                edge = expected_edges.get(key[0])
                if not edge:
                    raise ValueError(f"unrelated package changed: {key}")
                expected = dict(old)
                dependencies = list(old.get("dependencies", []))
                index = next((i for i, existing in enumerate(dependencies) if existing > edge), len(dependencies))
                dependencies.insert(index, edge)
                expected["dependencies"] = dependencies
                if new != expected:
                    raise ValueError(f"unexpected change in {key[0]}")
            if original_sections[0] != sections[0]:
                raise ValueError("lockfile header changed")
            def raw_rows(parts):
                rows = {}
                for part in parts[1:]:
                    def value(field):
                        match = re.search(rf'^' + field + r' = "([^"]+)"$', part, re.MULTILINE)
                        return match.group(1) if match else ""
                    rows[(value("name"), value("version"), value("source"))] = part
                return rows
            old_raw, new_raw = raw_rows(original_sections), raw_rows(sections)
            for key in before:
                if key[0] not in expected_edges and old_raw[key] != new_raw[key]:
                    raise ValueError(f"unchanged row bytes changed: {key[0]}")
            for package, dependency in expected_edges.items():
                targets_found = [k for k in after if k[0] == dependency]
                if len(targets_found) != 1:
                    raise ValueError(f"missing or ambiguous new target {package} -> {dependency}")
            for identity in expected_rows:
                for dependency in after[identity].get("dependencies", []):
                    parts = dependency.split(" ", 2)
                    name = parts[0]
                    matches = [k for k in after if k[0] == name and (len(parts) < 2 or k[1] == parts[1]) and (len(parts) < 3 or k[2] == parts[2].strip("()"))]
                    if len(matches) != 1:
                        raise ValueError(f"new row references missing or ambiguous package {dependency}")
            output = candidate.replace("\n", eol).encode("utf-8")
            results.append({"path": relative, "status": "ok", "actions": sorted(actions), "old_sha256": digest(data), "candidate_sha256": digest(output), "added_packages": sorted(k[0] for k in expected_rows), "eol": "CRLF" if eol == "\r\n" else "LF"})
        except (OSError, UnicodeError, ValueError, KeyError, tomllib.TOMLDecodeError) as error:
            results.append({"path": relative, "status": "outlier", "reason": str(error)})
    summary = {"ok": sum(r["status"] == "ok" for r in results), "excluded": sum(r["status"] == "excluded" for r in results), "outliers": sum(r["status"] == "outlier" for r in results)}
    REPORT.write_text(json.dumps({"summary": summary, "results": results}, ensure_ascii=False, indent=2) + "\n")
    print(json.dumps(summary))
    return int(summary["outliers"] != 0)


if __name__ == "__main__":
    raise SystemExit(main())
