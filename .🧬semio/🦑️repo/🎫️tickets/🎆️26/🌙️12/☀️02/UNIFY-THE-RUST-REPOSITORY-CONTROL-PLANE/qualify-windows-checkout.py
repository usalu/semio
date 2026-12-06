"""🪟 Cross-link the full Windows x64 Repo release from the exact held checkout."""
from pathlib import Path
import hashlib
import json
import os
import shutil
import subprocess
import sys

sys.dont_write_bytecode = True
import tempfile

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
from cross_target_cache import prepare_cross_target
from verify_platform_source import verify_platform_source
from windows_cross_tools import WINDOWS_CROSS_TARGET, configure_windows_cross_tools
if len(sys.argv)!=3 and not (len(sys.argv)==5 and sys.argv[3]=="--retire-qualified"):
    raise SystemExit("Pass the sealed checkout and its verified materials receipt, optionally --retire-qualified <prior cut>")
cut=Path(sys.argv[1]).resolve(strict=True)
seal=Path(sys.argv[2]).resolve(strict=True)
subject=verify_platform_source(cut,seal)
receipt=json.loads((cut/".snapshot.json").read_bytes())
digest=hashlib.sha256((cut/".snapshot.rows").read_bytes()).hexdigest()
assert cut.name==digest[:12] and digest==receipt["digest"]==subject["sourceDigest"]
lock=hashlib.sha256((cut/"Cargo.lock").read_bytes()).hexdigest()
assert lock==subject["lock"]
workspace = Path(receipt["origin"]).resolve(strict=True)
assert cut.parent == workspace / ".cache/s"
work = generated / "windows-release" / cut.name
work.mkdir(parents=True, exist_ok=True)
target = WINDOWS_CROSS_TARGET
toolchain = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
manifest = next(cut.glob("🧰*/🛍*/🦑*/🔨*/⌨️cli/📦*/🦀*rust/Cargo.toml"))
bun = next((Path.home() / "Library/Caches/semio/runtimes/bun").glob("*/bun"))
flags = "-C target-feature=+crt-static"
environment = dict(os.environ, CARGO_HOME=str(generated/"cargo-home"), CARGO_TARGET_DIR=str(work.parent/"cargo"),
                   RUSTC=str(toolchain/"rustc"), CARGO_INCREMENTAL="0", SEMIO_BUILD_MODE="release",
                   SEMIO_WORKSPACE_ROOT=str(cut), SEMIO_TOOL_BUN=str(bun),
                   CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_RUSTFLAGS=flags)
configure_windows_cross_tools(environment, generated)
for override in ("CARGO_BUILD_BUILD_DIR", "RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER"):
    environment.pop(override, None)
environment.update(RUSTC_WRAPPER="", RUSTC_WORKSPACE_WRAPPER="")
command = [toolchain/"cargo", "-Z", "unstable-options", "build", "--manifest-path", manifest, "--bin", "repo", "--target", target,
           "--jobs", os.environ.get("SEMIO_QUALIFICATION_WINDOWS_JOBS","1"), "--release", "--frozen", "--message-format", "json-render-diagnostics"]
if len(sys.argv) == 5:
    prior = sys.argv[4]
    if len(prior) != 12 or any(character not in "0123456789abcdef" for character in prior):
        raise ValueError("A prior qualified checkout ID is required")
    routes = generated/"routes"
    previous = json.loads((routes/(prior+"-windows-subject.json")).read_bytes())
    verified = json.loads((routes/(prior+"-windows-rebuild-verified.json")).read_bytes())
    frozen = Path(previous["binary"])
    release = work.parent/prior
    with frozen.open("rb") as stream:
        frozen_digest = hashlib.file_digest(stream, "sha256").hexdigest()
    if (previous["cut"][:12] != prior
            or previous["target"] != target or previous["profile"] != "release"
            or previous["source"] != verified["source"] or previous["sha256"] != verified["sha256"]
            or not frozen.resolve(strict=True).is_relative_to(release) or frozen.is_symlink()
            or frozen.stat().st_nlink != 1 or frozen_digest != previous["sha256"]
            or frozen.stat().st_size != previous["bytes"]):
        raise ValueError("The previous Windows release has no independent frozen binary witness")
    cache_base = work.parent/"qualified"
    namespace, actual_target, profile, name = Path(verified["executable"]).relative_to(cache_base).parts
    if (actual_target, profile, name) != (target, "release", "repo.exe"):
        raise ValueError("The previous Windows compiler output is outside the expected profile")
    previous_graph = json.loads((routes/(prior+"-windows-unit-graph.json")).read_bytes())
    packages = {unit["pkg_id"] for unit in previous_graph["units"] if unit["pkg_id"].startswith("path+file:")}
    if len(packages) != verified["cargo"]["firstPartyPackages"]:
        raise ValueError("The previous Windows unit graph does not match the independent package count")
    environment.pop("SEMIO_QUALIFICATION_MIN_FREE_MIB", None)
    before = shutil.disk_usage(work.parent).free
    with prepare_cross_target(toolchain/"cargo", manifest, cut, digest, target, cache_base, environment,
                              workspace.parent, native_materials=(generated/"windows-link/llvm-mingw-20261202-ucrt-macos-universal",),
                              retire=(namespace, previous["cut"], packages)):
        after = shutil.disk_usage(work.parent).free
        print(json.dumps({"retired": previous["cut"], "source": digest, "preservedSha256": frozen_digest,
                          "cacheNamespace": namespace, "freeBytesBefore": before, "freeBytesAfter": after,
                          "recoveredBytes": after-before}), flush=True)
    raise SystemExit(0)
with tempfile.TemporaryDirectory(dir=work) as temporary:
    staging = Path(temporary)
    with (generated/"routes"/(cut.name+"-windows-build.log")).open("wb") as output:
        with prepare_cross_target(toolchain/"cargo", manifest, cut, digest, target, work.parent/"qualified", environment, workspace.parent,
                                  native_materials=(generated/"windows-link/llvm-mingw-20261202-ucrt-macos-universal",)) as build_env:
            result = subprocess.run([*command,"--artifact-dir",staging], cwd=workspace.parent, env=build_env, stdout=output, stderr=subprocess.STDOUT)
    if result.returncode:
        sys.exit(result.returncode)
    if verify_platform_source(cut,seal) != subject:
        raise ValueError("Held release source changed during compilation")
    exported = staging/"repo.exe"
    assert exported.is_file() and not exported.is_symlink()
    with exported.open("rb") as source:
        sha = hashlib.file_digest(source,"sha256").hexdigest()
    binary = work/sha[:16]/"repo.exe"
    binary.parent.mkdir(exist_ok=True)
    physical = staging/"frozen.exe"
    shutil.copyfile(exported,physical)
    physical.chmod(0o555)
    try:
        os.link(physical,binary)
    except FileExistsError:
        pass
    with binary.open("rb") as selected:
        assert hashlib.file_digest(selected,"sha256").hexdigest() == sha
    record = {"cut":digest,"lock":lock,"target":target,"profile":"release","binary":str(binary),
              "bytes":binary.stat().st_size,"sha256":sha,"source":subject}
    archiver = Path(environment["AR_" + target.replace("-", "_")])
    result = subprocess.check_output([sys.executable, ticket/"verify-dashboard-windows-pe.py",
        archiver.with_name("llvm-readobj"), "--repo-only", binary, "--static-runtime"], timeout=120)
    pe = json.loads(result)
    if pe["sha256"] != sha or pe["bytes"] != record["bytes"]:
        raise ValueError("Independent Windows parser inspected a different executable")
    inspection = staging/"inspection.json"
    inspection.write_bytes(result)
    os.replace(inspection,generated/"routes"/(cut.name+"-windows-optimized-pe.json"))
    pending=staging/"receipt.json"
    pending.write_text(json.dumps(record)+"\n")
    os.replace(pending,generated/"routes"/(cut.name+"-windows-subject.json"))
print(json.dumps(record))
