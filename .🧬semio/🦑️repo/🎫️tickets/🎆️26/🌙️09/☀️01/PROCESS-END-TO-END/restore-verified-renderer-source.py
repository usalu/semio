from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import base64
import hashlib
import json
import os
import subprocess
import sys
import tempfile


def peer_rows(origin, paths, workspace):
    request = json.dumps({"paths": paths}, ensure_ascii=False)
    response = subprocess.run(
        ["repo", "fleet", "mesh", "call", origin, "read", "--json", "--input=" + request],
        cwd=workspace, capture_output=True, timeout=85, encoding="utf-8",
    )
    response.check_returncode()
    reply = json.loads(response.stdout)
    if not reply["ok"]:
        raise ValueError(origin + " refused the authorized source read")
    return {row["path"]: row for row in reply["result"]["rows"] if "base64" in row}


def verified_source(row, authority):
    data = base64.b64decode(row["base64"], validate=True)
    checksum = hashlib.sha256(data).hexdigest()
    if checksum != authority["sha256"] or checksum != row["sha256"] or len(data) != authority["bytes"]:
        raise ValueError("the current file differs from the agreed peer bytes")
    data.decode("utf-8")
    return data


def authorities_by_read(authorities):
    origins = defaultdict(list)
    for authority in authorities:
        origins[authority["peers"][0]].append(authority)
    for origin, authorities in origins.items():
        group, size = [], 0
        for authority in authorities:
            if group and size + authority["bytes"] > 20000:
                yield origin, group
                group, size = [], 0
            group.append(authority)
            size += authority["bytes"]
        if group:
            yield origin, group


def prepare(read, workspace):
    origin, group = read
    try:
        replies = peer_rows(origin, [row["path"] for row in group], workspace)
    except (OSError, ValueError, subprocess.SubprocessError):
        replies = {}
    prepared, problems = [], []
    for authority in group:
        path = authority["path"]
        try:
            raw = replies.get(path)
            if raw is None:
                raw = peer_rows(authority["peers"][1], [path], workspace)[path]
            prepared.append((authority, verified_source(raw, authority)))
        except (KeyError, OSError, ValueError, subprocess.SubprocessError) as error:
            problems.append((path, str(error)))
    return prepared, problems


def restore(workspace, destination, data, generated):
    target = workspace / destination
    if not target.resolve().is_relative_to(workspace) or len(str(target.resolve())) > 256:
        raise ValueError("source path lies outside the allowed workspace or path length")
    if target.name == "AGENTS.md":
        raise ValueError("protected workspace instructions")
    target.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=generated, prefix="source-recovery-", delete=False) as staging:
        staging.write(data)
        os.chmod(staging.name, 0o644)
        temporary = Path(staging.name)
    try:
        try:
            os.link(temporary, target)
            return "restored"
        except FileExistsError:
            if target.is_symlink() or target.read_bytes() != data:
                raise ValueError("live file differs; left it intact")
            return "already present"
    finally:
        temporary.unlink()


def main():
    workspace = Path(sys.argv[1]).resolve()
    manifest = Path(sys.argv[2])
    generated = manifest.parent / "🗑️generated"
    authorities = json.loads(manifest.read_text())
    if len(sys.argv) > 3:
        requested = set(sys.argv[3:])
        authorities = [row for row in authorities if row["path"] in requested]
        if {row["path"] for row in authorities} != requested:
            raise ValueError("requested paths must have verified authorities")
    with ThreadPoolExecutor(max_workers=5) as pool:
        results = list(pool.map(lambda read: prepare(read, workspace), authorities_by_read(authorities)))
    failures = 0
    for prepared, problems in results:
        for path, error in problems:
            print("held", path, error, flush=True)
            failures += 1
        for authority, data in prepared:
            path = authority["path"]
            try:
                status = restore(workspace, path, data, generated)
                print(status, path, flush=True)
            except (OSError, ValueError) as error:
                print("held", path, error, flush=True)
                failures += 1
    return int(bool(failures))


if __name__ == "__main__":
    raise SystemExit(main())
