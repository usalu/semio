#!/usr/bin/env python3
"""🔒️ Refresh and dry-run the media leaf lock transition without modifying locks."""
import hashlib
import json
import os
import re
from pathlib import Path
import runpy
import tomllib

ROOT = Path.cwd()
TICKET = Path(__file__).resolve().parent
REPORT = TICKET / "🗑️generated/media-leaf-refresh.json"
BASE = ROOT / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media"
LEAF = BASE / "📥️original-media/📦️packages/🦀️rust/Cargo.toml"
HELPERS = runpy.run_path(str(TICKET / "🐍️lock-dry-run.py"))
PARENT = "semio-plugin-decl-media"
CHILD = "semio-plugin-decl-original-media"
SKIP = {".git", ".cache", ".🧬semio", "node_modules", "target", "🗑️generated"}
PRODUCTION = ["semio-framework", "semio-framework-hash", "semio-framework-job", "semio-framework-replication-command-ingress", "semio-framework-value", "semio-framework-value-persistent"]
PARENT_REMOVE = ["semio-framework-hash", "semio-framework-replication-command-ingress", "semio-framework-value-persistent"]


def digest(data):
    return hashlib.sha256(data).hexdigest()


def new_row(include_dev):
    deps = PRODUCTION + (["serde_json"] if include_dev else [])
    return '[[package]]\nname = "' + CHILD + '"\nversion = "0.1.0"\ndependencies = [\n' + "".join(f' "{dep}",\n' for dep in deps) + ' ]\n'.replace(" ]", "]")


def main():
    manifest_bytes = LEAF.read_bytes()
    manifest = tomllib.loads(manifest_bytes.decode())
    if manifest["package"]["name"] != CHILD or sorted(manifest["dependencies"]) != PRODUCTION:
        raise ValueError("staged leaf production dependencies differ from plan")
    if sorted(manifest["dev-dependencies"]) != ["semio-framework-job", "serde_json"]:
        raise ValueError("staged leaf dev dependencies differ from plan")
    rows = []
    outliers = []
    for directory, dirs, files in os.walk(ROOT):
        dirs[:] = [d for d in dirs if d not in SKIP]
        if "Cargo.lock" not in files or "Cargo.toml" not in files:
            continue
        lock = Path(directory) / "Cargo.lock"
        manifest_path = Path(directory) / "Cargo.toml"
        if "workspace" not in tomllib.loads(manifest_path.read_text()):
            continue
        relative = lock.relative_to(ROOT).as_posix()
        try:
            data = lock.read_bytes()
            eol = "\r\n" if b"\r\n" in data else "\n"
            if eol == "\r\n" and data.count(b"\n") != data.count(b"\r\n"):
                raise ValueError("mixed line endings")
            text = data.decode().replace("\r\n", "\n")
            sections = text.split("[[package]]")
            before = HELPERS["parsed"](text)
            if not any(k[0] == PARENT for k in before):
                continue
            if any(k[0] == CHILD for k in before):
                raise ValueError("leaf package already present")
            index = HELPERS["named"](sections, PARENT)
            original = sections[index]
            replacement = HELPERS["add_edge"](original, CHILD)
            removals = PARENT_REMOVE + ([] if relative == "Cargo.lock" else ["serde_json"])
            for dep in removals:
                line = f' "{dep}",\n'
                if replacement.count(line) != 1:
                    raise ValueError(f"parent dependency missing or duplicated: {dep}")
                replacement = replacement.replace(line, "", 1)
            sections[index] = replacement
            template = new_row(relative == "Cargo.lock")
            added = HELPERS["add_row"](sections, template)
            candidate = "[[package]]".join(sections)
            after = HELPERS["parsed"](candidate)
            if set(after) - set(before) != {added} or set(before) - set(after):
                raise ValueError("unexpected package additions or removals")
            expected = dict(before[next(k for k in before if k[0] == PARENT)])
            deps = list(expected.get("dependencies", []))
            for dep in removals:
                if deps.count(dep) != 1:
                    raise ValueError(f"parent parsed dependency missing or duplicated: {dep}")
                deps.remove(dep)
            deps.insert(next((i for i, existing in enumerate(deps) if existing > CHILD), len(deps)), CHILD)
            expected["dependencies"] = deps
            for key, old in before.items():
                if after[key] != (expected if key[0] == PARENT else old):
                    raise ValueError(f"unrelated package change: {key}")
            for dep in after[added]["dependencies"]:
                if sum(k[0] == dep for k in after) != 1:
                    raise ValueError(f"missing or ambiguous leaf dependency: {dep}")
            def raw_rows(parts):
                result = {}
                for part in parts[1:]:
                    def value(field):
                        match = re.search(rf'^' + field + r' = "([^"]+)"$', part, re.MULTILINE)
                        return match.group(1) if match else ""
                    result[(value("name"), value("version"), value("source"))] = part
                return result
            old_sections = text.split("[[package]]")
            old_raw, new_raw = raw_rows(old_sections), raw_rows(sections)
            if old_sections[0] != sections[0]:
                raise ValueError("lockfile header changed")
            for key in before:
                if key[0] != PARENT and old_raw[key] != new_raw[key]:
                    raise ValueError(f"unrelated raw row changed: {key}")
            if digest(lock.read_bytes()) != digest(data):
                raise ValueError("lock changed during dry run")
            rows.append({"path": relative, "sha256": digest(data), "media_row_sha256": digest(original.replace("\n", eol).encode()), "candidate_sha256": digest(candidate.replace("\n", eol).encode()), "eol": "CRLF" if eol == "\r\n" else "LF", "leaf_row": "root" if relative == "Cargo.lock" else "dependent"})
        except (OSError, UnicodeError, ValueError, KeyError, tomllib.TOMLDecodeError) as error:
            outliers.append({"path": relative, "reason": str(error)})
    rows.sort(key=lambda row: row["path"])
    parent_path = BASE / "📦️packages/🦀️rust/Cargo.toml"
    parent_bytes = parent_path.read_bytes()
    parent_text = parent_bytes.decode()
    parent_data = tomllib.loads(parent_text)
    candidate_text = parent_text
    for dep in PARENT_REMOVE + ["serde_json"]:
        lines = candidate_text.splitlines(keepends=True)
        matching = [line for line in lines if line.startswith(dep + " =")]
        if len(matching) != 1:
            raise ValueError(f"parent manifest dependency missing or duplicated: {dep}")
        candidate_text = candidate_text.replace(matching[0], "", 1)
    candidate_text = candidate_text.replace("[dependencies]\n", "[dependencies]\n" + f'{CHILD} = {{ path = "../../📥️original-media/📦️packages/🦀️rust" }}\n', 1)
    candidate_text = candidate_text.replace("[dev-dependencies]\n", "[dev-dependencies]\nserde_json = \"1.0.140\"\n", 1)
    candidate_manifest = tomllib.loads(candidate_text)
    for dep in PARENT_REMOVE:
        parent_data["dependencies"].pop(dep)
    serde = parent_data["dependencies"].pop("serde_json")
    parent_data["dependencies"][CHILD] = {"path": "../../📥️original-media/📦️packages/🦀️rust"}
    parent_data["dev-dependencies"]["serde_json"] = serde
    if parent_data != candidate_manifest:
        raise ValueError("unexpected parent manifest change")
    result = {"schema": "semio.note.media-leaf-refresh/v1", "leafManifestSha256": digest(manifest_bytes), "leafRootSha256": digest((BASE / "📥️original-media/🌱️crate.rs").read_bytes()), "parentManifestSha256": digest((BASE / "📦️packages/🦀️rust/Cargo.toml").read_bytes()), "parentSourceSha256": digest((BASE / "🦀️.rs").read_bytes()), "rootWorkspaceManifestSha256": digest((ROOT / "Cargo.toml").read_bytes()), "parentDependencyToInsert": CHILD, "parentDependenciesToRemove": PARENT_REMOVE, "parentSerdeJson": "move to dev-dependencies; root lock retains edge, dependent locks remove it", "parentCandidateSha256": digest(candidate_text.encode()), "packageRows": {"root": new_row(True), "dependent": new_row(False)}, "locks": rows, "outliers": outliers}
    REPORT.write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n")
    print(json.dumps({"locks": len(rows), "outliers": len(outliers), "reportSha256": digest(REPORT.read_bytes())}))
    return int(bool(outliers))


if __name__ == "__main__":
    raise SystemExit(main())
