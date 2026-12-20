import json
import re
import sys
from pathlib import PurePosixPath
from posixpath import normpath

fixture = json.load(sys.stdin)
root = PurePosixPath("/held")
ident = r"[A-Za-z_][A-Za-z0-9_]*"
cargo_name = r"[A-Za-z0-9_][A-Za-z0-9_-]{0,127}"


def resolve(case, executable):
    request = fixture["selector"] | case.get("selector", {})
    target = request["target"]
    test = target.get("name")
    options = {"lib": {"kind"}, "test": {"kind", "name"}}
    if set(request) != set(fixture["selector"]) or set(target) != options.get(target["kind"]):
        return "request"
    manifest = request["manifest"]
    segments = manifest.split("/")
    if (
        request["version"] != 1
        or not re.fullmatch(r"[a-f0-9]{64}", request["digest"])
        or len(manifest) > 256
        or segments[-1] != "Cargo.toml"
        or any(not part or part[-1] in ". " or re.search(r'[\\:"<>|?*\x00-\x1f]', part) for part in segments[:-1])
        or not re.fullmatch(cargo_name, request["package"])
        or (target["kind"] == "test" and not re.fullmatch(cargo_name, test))
        or len(request["filter"]) > 256
        or not re.fullmatch(ident + r"(?:::" + ident + r")*", request["filter"])
    ):
        return "request"

    paths = dict(zip(fixture["paths"], fixture["paths"])) | case.get("paths", {})

    def physical(name):
        observed = paths.get(name)
        return PurePosixPath(normpath(root / observed)) if observed is not None else None

    def inside(name):
        path = physical(name)
        return path is not None and root in path.parents

    held = fixture["held"] | case.get("held", {})
    metadata = fixture["metadata"] | case.get("metadata", {})
    if held["digest"] != request["digest"] or physical(manifest) != root / manifest or physical(metadata["workspace_root"]) != (root / manifest).parent:
        return "source"
    owners = [
        pkg for pkg in metadata["packages"]
        if pkg["id"] in metadata["workspace_members"] and pkg["name"] == request["package"]
    ]
    if len(owners) != 1 or metadata.get("duplicate_package"):
        return "package"
    owner, = owners
    if not inside(owner["manifest_path"]):
        return "source"
    cargo_kind = {"test"} if test else {"lib", "rlib", "dylib", "cdylib", "staticlib", "proc-macro"}
    targets = [
        row for row in owner["targets"]
        if cargo_kind.intersection(row["kind"]) and (test is None or row["name"] == test)
    ]
    if len(targets) != 1 or metadata.get("duplicate_target"):
        return "target"
    selected, = targets
    if not selected["test"] or not re.fullmatch(cargo_name, selected["name"]):
        return "target"
    if not inside(selected["src_path"]):
        return "source"
    binary = selected["name"].replace("-", "_")
    if executable:
        selector = ["--test", test] if test else ["--lib"]
        return {
            "request": request,
            "cwd": str(root),
            "packageId": owner["id"],
            "target": {"kind": target["kind"], "name": selected["name"]},
            "source": str(physical(selected["src_path"])),
            "binary": binary,
            "arguments": [
                "test", "--manifest-path", str(root / manifest), "--offline", "--locked", "-p", request["package"],
            ]
            + selector
            + ["--no-run", "--message-format=json"],
        }
    return {
        "binary": binary,
        "arguments": [
            "test", "--manifest-path", manifest, "--offline", "--locked", "-p", request["package"],
        ]
        + (["--test", test] if test else ["--lib"])
        + ["--no-fail-fast", "--", request["filter"], "--exact"],
    }


json.dump([resolve(case, sys.argv[1:] == ["executable"]) for case in fixture["cases"]], sys.stdout)
