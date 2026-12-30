"""🔎 Verifies exact compact Cargo manifest inputs and their prospective local paths."""

import hashlib
import json
import os
import re
import sys
import tomllib
from pathlib import Path


def main():
    stage = sys.argv[1]
    if not re.fullmatch(r"[a-z0-9][a-z0-9-]{0,15}", stage):
        raise ValueError("Provide one compact batch name")
    ticket = Path(__file__).resolve().parent
    workspace = Path.cwd().resolve()
    root = ticket / "🗑️generated" / stage
    parts = sorted(root.iterdir())
    if not parts or any(not re.fullmatch(r"[0-9]{2}", part.name) for part in parts):
        raise ValueError("Expected numbered stage parts")
    objects, deletes = {}, set()
    for part in parts:
        descriptor = json.loads((part / "stage.json").read_bytes())
        for path, digest in descriptor["objects"].items():
            if path in objects or not re.fullmatch(r"[a-f0-9]{64}", digest):
                raise ValueError("Repeated path or invalid stage object pin " + path)
            objects[path] = (part / "objects" / digest, digest)
        deletes.update(descriptor["deletes"])
    if objects.keys() & deletes:
        raise ValueError("Staged path is also scheduled for deletion")

    def relative(path, tail):
        destination = os.path.normpath(os.path.join(os.path.dirname(path), tail))
        if os.path.isabs(destination) or destination == ".." or destination.startswith(".." + os.sep):
            raise ValueError("Local path leaves the workspace")
        return Path(destination).as_posix()

    def exists(path):
        return path not in deletes and (path in objects or (workspace / path).is_file())

    notes, checks, count = [], 0, 0
    dep_tables = ("dependencies", "dev-dependencies", "build-dependencies")
    for path, (object_path, digest) in sorted(objects.items()):
        if path.rsplit("/", 1)[-1] != "Cargo.toml":
            continue
        count += 1
        data = object_path.read_bytes()
        if hashlib.sha256(data).hexdigest() != digest:
            raise ValueError("Stage object changed " + path)
        manifest = tomllib.loads(data.decode("utf-8"))
        local_targets = []
        scopes = [manifest, manifest.get("workspace", {}), *manifest.get("target", {}).values()]
        for scope in scopes:
            for table in dep_tables:
                for dependency, spec in scope.get(table, {}).items():
                    if isinstance(spec, dict) and "path" in spec:
                        local_targets.append(("dependency " + dependency, os.path.join(spec["path"], "Cargo.toml")))
        for table in [*manifest.get("patch", {}).values(), manifest.get("replace", {})]:
            for dependency, spec in table.items():
                if isinstance(spec, dict) and "path" in spec:
                    local_targets.append(("override " + dependency, os.path.join(spec["path"], "Cargo.toml")))
        workspace_path = manifest.get("package", {}).get("workspace")
        if workspace_path is not None:
            local_targets.append(("package workspace", os.path.join(workspace_path, "Cargo.toml")))
        for name in ("bin", "example", "test", "bench", "lib"):
            values = manifest.get(name, [])
            for target in [values] if isinstance(values, dict) else values:
                if "path" in target:
                    local_targets.append((name + " target", target["path"]))
        build = manifest.get("package", {}).get("build")
        if isinstance(build, str):
            local_targets.append(("build script", build))
        for kind, target in local_targets:
            checks += 1
            candidate = relative(path, target)
            if not exists(candidate):
                notes.append({"manifest": path, "kind": kind, "missing": candidate})
    print(json.dumps({"manifests": count, "localPaths": checks, "problemCount": len(notes), "problems": notes[:24]}, ensure_ascii=False))
    return int(bool(notes))


if __name__ == "__main__":
    sys.exit(main())
