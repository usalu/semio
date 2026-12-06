"""🔒 Prepare source-bound Cargo intermediates for an immutable platform qualification."""

from contextlib import contextmanager
from hashlib import file_digest, sha256
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import tempfile
import tomllib
from urllib.parse import unquote, urlsplit


def encoded(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":")).encode()


@contextmanager
def cache_lock(path):
    with path.open("a+b") as stream:
        if os.name == "nt":
            import msvcrt

            stream.seek(0, os.SEEK_END)
            if stream.tell() == 0:
                stream.write(b"\0")
                stream.flush()
            stream.seek(0)
            msvcrt.locking(stream.fileno(), msvcrt.LK_NBLCK, 1)
            try:
                yield
            finally:
                stream.seek(0)
                msvcrt.locking(stream.fileno(), msvcrt.LK_UNLCK, 1)
        else:
            import fcntl

            fcntl.flock(stream, fcntl.LOCK_EX | fcntl.LOCK_NB)
            yield


def unit_contract(units, cut, lock):
    by_index = [{k: v for k, v in u.items() if k != "dependencies"} for u in units]
    registered = {(p["source"], p["name"], p["version"]): p["checksum"] for p in lock["package"] if p.get("source", "").startswith("registry+")}
    local, rows = {}, []
    isolated = False
    for unit, identity in zip(units, by_index, strict=True):
        package = unit["pkg_id"]
        origin, _, fragment = package.rpartition("#")
        if package.startswith("path+file:"):
            path = urlsplit(origin.removeprefix("path+"))
            physical = unquote(path.path)
            if path.netloc:
                physical = "//" + path.netloc + physical
            if os.name == "nt" and physical.startswith("/") and physical[2:3] == ":":
                physical = physical[1:]
            directory = Path(physical).resolve(strict=True)
            if not directory.is_relative_to(cut):
                raise ValueError(f"First-party compiler unit escaped the held Source: {package}")
            name, marker, version = fragment.rpartition("@")
            if not marker:
                name = tomllib.loads((directory / "Cargo.toml").read_text())["package"]["name"]
            spec = f"{name}@{version}"
            if spec in local and local[spec] != package:
                isolated = True
            local[spec] = package
            continue
        if not origin.startswith("registry+"):
            isolated = True
            continue
        name, _, version = fragment.rpartition("@")
        checksum = registered.get((origin, name, version))
        if not checksum or not re.fullmatch(r"[a-f0-9]{64}", checksum):
            raise ValueError(f"Registry unit has no exact locked checksum: {package}")
        dependencies = []
        for edge in unit["dependencies"]:
            child = by_index[edge["index"]]
            if not child["pkg_id"].startswith("registry+"):
                isolated = True
            dependencies.append(({k: v for k, v in edge.items() if k != "index"}, child))
        rows.append((identity, checksum, sorted(dependencies, key=encoded)))
    if not local:
        raise ValueError("An exact bounded first-party Cargo closure is required")
    local_names = {spec.rpartition("@")[0] for spec in local}
    isolated |= any(name in local_names for _, name, _ in registered)
    return sorted(local), sorted(rows, key=encoded), isolated


def native_contract(cargo, target, env, cwd, materials):
    prefixes = ("CARGO_TARGET_", "CC_", "CXX_", "AR_", "CFLAGS_", "CXXFLAGS_", "ARFLAGS_", "LDFLAGS_", "PKG_CONFIG_")
    names = {"RUSTC", "RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "CC", "CXX", "AR", "CFLAGS", "CXXFLAGS", "ARFLAGS",
             "LDFLAGS", "SDKROOT", "MACOSX_DEPLOYMENT_TARGET", "LIBRARY_PATH", "CPATH", "PATH"}
    settings = {k: v for k, v in env.items() if k in names or k.startswith(prefixes)}
    def compiler_query(*args):
        return subprocess.check_output([env["RUSTC"], *args], cwd=cwd, env=env, text=True, timeout=15).strip()
    host = next(line.removeprefix("host: ") for line in compiler_query("-vV").splitlines() if line.startswith("host: "))
    dirs = [compiler_query("--print", "target-libdir", "--target", triple) for triple in {host, target}]
    roots = {Path(path).resolve(strict=True) for path in (cargo, env["RUSTC"], *dirs, *materials)}
    tools = {"CC", "CXX", "AR", "HOST_CC", "HOST_CXX", "HOST_AR", "TARGET_CC", "TARGET_CXX", "TARGET_AR"}
    for triple in {host, target}:
        tools.add("CARGO_TARGET_" + triple.upper().replace("-", "_") + "_LINKER")
        tools.update(f"{name}_{suffix}" for name in ("CC", "CXX", "AR") for suffix in (triple, triple.replace("-", "_")))
    settings.update({key: env[key] for key in tools if key in env})
    for key, value in settings.items():
        if key in tools and value:
            program = value if Path(value).is_file() else shlex.split(value)[0]
            path = shutil.which(program, path=env.get("PATH"))
            if not path:
                raise ValueError(f"Physical native compiler required for {key}")
            roots.add(Path(path).resolve(strict=True))
        if key.endswith("RUSTFLAGS"):
            for path in re.findall(r"-fuse-ld=([^\x1f\s]+)", value):
                if Path(path).is_absolute():
                    roots.add(Path(path).resolve(strict=True))
    files = 0
    budget = 2 << 30
    observed = []
    for root in sorted(roots):
        digest = sha256()
        entries = []
        for entry in root.rglob("*") if root.is_dir() else (root,):
            files += 1
            if files > 65536:
                raise ValueError("External tool material exceeds the file limit")
            entries.append(entry)
        for entry in sorted(entries):
            name = entry.relative_to(root).as_posix()
            if entry.is_symlink():
                actual = entry.resolve(strict=True)
                if not any(actual == source or actual.is_relative_to(source) for source in roots):
                    raise ValueError(f"Undeclared external tool material: {entry}")
                digest.update(encoded((name, "link", os.readlink(entry))))
            elif entry.is_dir():
                digest.update(encoded((name, "directory")))
            else:
                facts = entry.stat()
                budget -= facts.st_size
                if budget < 0 or not entry.is_file():
                    raise ValueError(f"Unbounded external tool material: {entry}")
                with entry.open("rb") as stream:
                    digest.update(encoded((name, facts.st_mode & 0o777, file_digest(stream, "sha256").hexdigest())))
        observed.append((str(root), digest.hexdigest()))
    return {"environment": settings, "materials": observed}


def component_digests(external):
    """🔎 Hash independent key components without emitting environment values or paths."""
    def fingerprint(value):
        return sha256(encoded(value)).hexdigest()

    native = external["native"]
    return {
        "target": fingerprint(external["target"]),
        "registry": fingerprint(external["registry"]),
        "settings": fingerprint(native["environment"]),
        "materials": fingerprint(native["materials"]),
        "settingDigests": {key: fingerprint((key, value)) for key, value in native["environment"].items()},
        "materialDigests": {fingerprint(path): digest for path, digest in native["materials"]},
        "sourceIsolation": fingerprint(external["source"]) if "source" in external else None,
    }


def persist_receipt(path, receipt):
    """💾 Atomically publish one ticket-owned qualification receipt."""
    name = None
    try:
        with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as pending:
            name = Path(pending.name)
            pending.write(encoded(receipt))
        os.replace(name, path)
    finally:
        if name is not None:
            name.unlink(missing_ok=True)


@contextmanager
def prepare_cross_target(cargo, manifest, cut, source, target, base, env, cwd, binary="repo", native_materials=(), retire=None):
    """🪪 Keep registry artifacts warm while rechecking all checkout-owned compiler work at a new cut."""
    if not re.fullmatch(r"[a-f0-9]{64}", source):
        raise ValueError("A full Source digest is required")
    base.mkdir(parents=True, exist_ok=True)
    def run(args, command_env=env):
        return subprocess.check_output([cargo, *args], cwd=cwd, env=command_env, timeout=180)
    graph = run(["-Z", "unstable-options", "build", "--unit-graph", "--manifest-path", manifest,
                 "--bin", binary, "--target", target, "--release", "--frozen"])
    units = json.loads(graph)["units"]
    if len(units) > 1024:
        raise ValueError("Cargo graph exceeds the qualification unit bound")
    local, registry, isolated = unit_contract(units, cut, tomllib.loads((cut / "Cargo.lock").read_text()))
    external = {"target": target, "registry": registry, "native": native_contract(cargo, target, env, cwd, native_materials)}
    if isolated:
        external["source"] = (str(cut), source)
    key = sha256(encoded(external)).hexdigest()
    components = component_digests(external)
    if retire is not None:
        namespace, previous_source, previous_packages = retire
        if isolated or not re.fullmatch(r"[a-f0-9]{16}", namespace):
            raise ValueError("A qualified reusable namespace is required for retirement")
        packages = {unit["pkg_id"] for unit in units if unit["pkg_id"].startswith("path+file:")}
        if packages != {item.replace("/.cache/s/"+previous_source[:12]+"/", "/.cache/s/"+cut.name+"/", 1)
                        for item in previous_packages}:
            raise ValueError("The previous Windows first-party package inventory differs")
    else:
        namespace = key[:16]
    cache = base / namespace
    build_env = {**env, "CARGO_TARGET_DIR": str(cache), "CARGO_BUILD_BUILD_DIR": str(cache)}
    floor = build_env.pop("SEMIO_QUALIFICATION_MIN_FREE_MIB", None)
    with cache_lock(base / (namespace + ".lock")):
        ledger = base / (namespace + ".source.json")
        expected = {"version": 1, "registryKey": key, "root": str(cut), "source": source}
        old = json.loads(ledger.read_bytes()) if ledger.exists() else None
        witness = base / (namespace + ".components.json")
        if retire is not None:
            observed = json.loads(witness.read_bytes())
            key = observed["registryKey"]
            if (not old or old.get("source") != previous_source or observed.get("version") != 1
                    or not re.fullmatch(r"[a-f0-9]{64}", key) or key[:16] != namespace
                    or any(observed["components"][name] != components[name] for name in ("target", "registry"))):
                raise ValueError("The qualified previous Source and unit plan do not own this cache namespace")
        if old is None and cache.exists():
            raise ValueError("Refusing intermediates without a Source observation")
        if old is not None and (retire is not None or old != expected):
            if old.get("version") != 1 or old.get("registryKey") != key:
                raise ValueError("Cross-target cache receipt differs from the registry unit plan")
            args = ["clean", "--manifest-path", manifest, "--target-dir", cache, "--release", "--frozen"]
            for package in sorted({spec.rpartition("@")[0] for spec in local}):
                args.extend(("--package", package))
            if cache.exists():
                run(args, build_env)
                run([*args, "--target", target], build_env)
        if retire is not None:
            yield build_env
            return
        if old != expected:
            persist_receipt(ledger, expected)
        receipt = {"version": 1, "registryKey": key, "components": components}
        persist_receipt(witness, receipt)
        print(json.dumps({"cache": str(cache), "registryUnits": len(registry), "source": source,
                          "transition": old is not None and old != expected, "identityComponents": components}), flush=True)
        if floor is not None:
            minimum = int(floor) * 2**20
            if minimum <= 0:
                raise ValueError("Cross compilation requires a positive physical disk floor")
            available = shutil.disk_usage(base).free
            print(json.dumps({"phase": "before-cross-compile", "freeBytes": available, "minimumBytes": minimum}), flush=True)
            if available < minimum:
                raise SystemExit("Physical disk has insufficient space for cross compilation")
        yield build_env
