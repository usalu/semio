"""🐧 Run the Ubuntu guest with read-only live Source and a private writable overlay."""
import argparse
from base64 import b64encode
import fcntl
import gzip
import hashlib
import io
import json
import re
import shlex
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile
import time

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("root", type=Path)
parser.add_argument("--memory", type=int, default=3072)
parser.add_argument("--phase",choices=["mount","audit","seed","install","docker"],default="mount")
parser.add_argument("--resume-seed")
parser.add_argument("--release", action="store_true")
parser.add_argument("--compiler-memory", type=int)
parser.add_argument("--source-view", type=Path)
parser.add_argument("--pause-test", type=Path)
parser.add_argument("--source-receipt", type=Path)
parser.add_argument("--retained-installation", type=Path)
parser.add_argument("--resume-docker", action="store_true")
parser.add_argument("--docker-size-gib", type=int, default=32)
parser.add_argument("--native-docker-fallback", action="store_true")
parser.add_argument("--adaptive-fallback", type=int, metavar="MINIMUM_MIB")
lifecycle = parser.add_mutually_exclusive_group()
lifecycle.add_argument("--replay-terminal-hooks", action="store_true")
lifecycle.add_argument("--terminal-hook-bodies", action="store_true")
lifecycle.add_argument("--postcreate-only", action="store_true")
lifecycle.add_argument("--rustup-provider-probe", action="store_true")
lifecycle.add_argument("--f3d-provider-probe", action="store_true")
parser.add_argument("--repair-interrupted-rustup", action="store_true")
parser.add_argument("--previous-docker-source")
parser.add_argument("--rooted-probe", type=Path)
parser.add_argument("--rooted-probe-sha")
parser.add_argument("--devcontainer-cli", type=Path)
parser.add_argument("--timeout", type=int, default=100)
args = parser.parse_args()
if args.release and args.phase != "install":
    parser.error("canonical release production requires the native install guest")
if args.resume_seed is not None and (args.phase != "install" or re.fullmatch(r"[a-f0-9]{64}", args.resume_seed) is None):
    parser.error("a verified seed digest can only resume the install phase")
if args.compiler_memory is not None and (args.phase != "install" or not 1280 <= args.compiler_memory <= args.memory):
    parser.error("a bounded compiler grant can only configure managed install")
root = args.root.resolve(strict=True)
if (args.source_view is None) != (args.source_receipt is None):
    parser.error("an immutable Source view requires its captured receipt")
if args.pause_test is not None and (args.phase != "audit" or not args.pause_test.is_file()
                                    or args.pause_test.stat().st_size > 16 * 1024**2):
    parser.error("the Linux pause probe requires one bounded ELF fixture and the audit phase")
if args.phase == "audit" and args.source_view is None:
    parser.error("the audit phase requires its immutable Source view")
if (args.phase == "docker") != (args.retained_installation is not None):
    parser.error("Docker verification requires a retained Linux installation")
if args.phase == "docker" and args.source_view is None:
    parser.error("Docker verification requires its immutable Source view")
if args.resume_docker and args.phase != "docker":
    parser.error("only a Docker build can resume its private backing disk")
if args.native_docker_fallback and (not args.resume_docker or args.devcontainer_cli is None):
    parser.error("the native fallback requires the verified declared container continuation")
if args.docker_size_gib != 32 and (not args.native_docker_fallback or not 33 <= args.docker_size_gib <= 128):
    parser.error("logical disk growth requires the private verified fallback and a size from 33 to 128 GiB")
if (args.replay_terminal_hooks or args.terminal_hook_bodies or args.postcreate_only or args.rustup_provider_probe or args.f3d_provider_probe) and not args.native_docker_fallback:
    parser.error("isolated lifecycle phases require the private native fallback")
if args.repair_interrupted_rustup and not args.postcreate_only:
    parser.error("repair is limited to the recorded private post-create interruption")
if args.adaptive_fallback is not None and (not args.native_docker_fallback
                                            or not 3072 <= args.adaptive_fallback <= args.memory <= 8192
                                            or args.adaptive_fallback % 256):
    parser.error("adaptive size requires a bounded native fallback and a 256 MiB-aligned minimum")
if args.previous_docker_source is not None and (not args.resume_docker
                                                or re.fullmatch(r"[a-f0-9]{64}", args.previous_docker_source) is None):
    parser.error("a Docker source update requires resuming from the exact previous receipt")
if args.devcontainer_cli is not None and (args.phase != "docker" or not args.devcontainer_cli.is_file()
                                           or args.devcontainer_cli.stat().st_size > 8 * 1024**2):
    parser.error("the declared devcontainer proof requires the Docker phase and a verified CLI archive")
if (args.rooted_probe is None) != (args.rooted_probe_sha is None):
    parser.error("a rooted path probe requires its SHA-256 digest")
if args.rooted_probe is not None and (args.phase != "docker" or not args.rooted_probe.is_file()
                                     or args.rooted_probe.stat().st_size > 16 * 1024**2
                                     or re.fullmatch(r"[a-f0-9]{64}", args.rooted_probe_sha) is None):
    parser.error("the rooted path probe requires a bounded Linux executable and the Docker phase")
view = args.source_view.resolve(strict=True) if args.source_view is not None else root
link_origin = root
if args.release and (view / ".snapshot.json").is_file():
    captured = json.loads((view / ".snapshot.json").read_bytes())
    link_origin = Path(captured["origin"])
    if not link_origin.is_absolute() or link_origin.resolve(strict=True) != link_origin:
        parser.error("release source dependency links require their physical original checkout")
receipt = args.source_receipt.read_bytes() if args.source_receipt is not None else None
if receipt is not None:
    assert 0 < len(receipt) <= 48 * 1024**2
    revision = hashlib.sha256(receipt).hexdigest()
ticket = Path(__file__).resolve().parent
artifacts = ticket / "🗑️generated"
boot = artifacts / "linux-guest"
ubuntu = artifacts / "devcontainer-base"
scratch_name = "linux-release-producer" if args.release else {"audit": "linux-source-guest", "docker": "linux-docker-guest"}.get(args.phase, "linux-pristine")
primary = artifacts / scratch_name
scratch = artifacts / "linux-docker-fallback" if args.native_docker_fallback else primary
scratch.mkdir(exist_ok=True)
release_output = scratch / "publication" if args.release else None
runner_lock = (scratch / "runner.lock").open("a+b")
try:
    fcntl.flock(runner_lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
except BlockingIOError:
    raise SystemExit("Another guest owns this private backing disk")
if release_output is not None:
    release_output.mkdir(exist_ok=True)
    if any(release_output.iterdir()):
        raise SystemExit("A retained native release already occupies the publication directory")

warden = Path.home() / "Library/Caches/semio/host-capacity/warden/disk-watermark.json"
production_log = artifacts / "linux-devcontainer-lifecycle-g215-declared-hooks.log"


def production_active():
    if not args.native_docker_fallback or not production_log.is_file():
        return False
    _, admitted, remaining = production_log.read_text(errors="replace").rpartition("[capacity] admitted command")
    return bool(admitted) and "\nGuest exit " not in remaining


def physical_disk():
    sample = json.loads(warden.read_bytes())
    return shutil.disk_usage(scratch).free, sample["thresholds"]["hardBytes"]


def physical_disk_safe():
    if args.phase not in ("install", "docker"):
        return True
    free, hard = physical_disk()
    if free < hard:
        print(f"Host backing disk reached {free} bytes free, below the warden floor of {hard}", flush=True)
        return False
    return True


if args.native_docker_fallback:
    minimum = args.adaptive_fallback if args.adaptive_fallback is not None else args.memory
    until = time.monotonic() + args.timeout
    show = 0
    while True:
        if production_active():
            raise SystemExit("The production container run already has admission")
        sample = json.loads(subprocess.check_output(["repo", "--lang=en", "capacity", "status", "--json"], cwd=root, timeout=15))
        physical = sample["host"]
        floor = sample["evaluation"]["floorMegabytes"]
        available = physical["availableMegabytes"]
        selected = min(args.memory, ((available - floor - 256) // 256) * 256)
        disk_free, disk_floor = physical_disk()
        if physical["pressure"] == "normal" and selected >= minimum and disk_free >= disk_floor:
            print(f"Native fallback guest {selected} MiB ({available} MiB available, {floor} MiB host floor)", flush=True)
            args.memory = selected
            break
        if args.adaptive_fallback is None or time.monotonic() >= until:
            raise SystemExit("The native fallback needs actual physical memory and disk above the host floors")
        if time.monotonic() >= show:
            print(f"Waiting for native fallback ({available} MiB memory, {physical['pressure']} pressure, "
                  f"{disk_free} disk bytes against {disk_floor} floor)", flush=True)
            show = time.monotonic() + 60
        time.sleep(8)


def member(name, content, mode):
    path = name.encode() + b"\x00"
    fields = (1, mode, 0, 0, 1, 0, len(content), 0, 0, 0, 0, len(path), 0)
    header = b"070701" + b"".join(f"{field:08x}".encode() for field in fields) + path
    return header + bytes(-len(header) % 4) + content + bytes(-len(content) % 4)


if not physical_disk_safe():
    raise SystemExit(75)
if args.native_docker_fallback and not (scratch / "data.raw").exists():
    with (primary / "runner.lock").open("a+b") as primary_lock:
        fcntl.flock(primary_lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        original = primary / "data.raw"
        assert not production_active() and (primary / "source.sha256").read_text().strip() == revision
        assert original.is_file() and not original.is_symlink() and original.stat().st_size == 32 * 1024**3
        candidate = scratch / "data.clone"
        assert not candidate.exists()
        subprocess.run(["/bin/cp", "-c", original, candidate], check=True, timeout=30)
        candidate.rename(scratch / "data.raw")
        (scratch / "source.sha256").write_text(revision + "\n")
initrd = scratch / "cold-initrd"
with initrd.open("wb") as stream:
    for layer in (boot / "initramfs", ubuntu / "rootfs.cpio.gz"):
        stream.write(bytes(-stream.tell() % 4))
        with layer.open("rb") as source:
            shutil.copyfileobj(source, stream)
    stream.write(bytes(-stream.tell() % 4))
    wire = member("cold-init", (ticket / "linux-pristine-init.sh").read_bytes(), 0o100755)
    if args.phase != "mount":
        wire += member("cold-network", (ticket / "linux-pristine-network.sh").read_bytes(), 0o100755)
        wire += member("oci-root/cold-seed", (ticket / "linux-pristine-seed.sh").read_bytes(), 0o100755)
        if args.release:
            wire += member("oci-root/cold-release", b"", 0o100644)
            wire += member("oci-root/cold-release-observation.mjs", (ticket / "export-native-linux-release-guest.mjs").read_bytes(), 0o100644)
            wire += member("oci-root/cold-release-install.sh", (ticket / "verify-native-linux-release-install.sh").read_bytes(), 0o100755)
            overlay = hashlib.sha256(str(view).encode()).hexdigest()[:16]
            wire += member("oci-root/cold-release-overlay", overlay.encode(), 0o100644)
        wire += member("oci-root/cold-isolate.mjs", (ticket / "linux-pristine-isolate.mjs").read_bytes(), 0o100644)
        wire += member("oci-root/cold-host-checkout", str(link_origin).encode(), 0o100644)
        wire += member("oci-root/usr/local/bin/node", (ubuntu / "node").read_bytes(), 0o100755)
        if args.retained_installation is not None:
            publication = args.retained_installation.resolve(strict=True)
            assert publication.parent == artifacts / "linux-installation-export" and publication.name in ("out", "host-out")
            binary = publication / "repo"
            assert 0 < binary.stat().st_size <= 96 * 1024**2
            native = binary.read_bytes()
            pair = json.loads((publication / "pair.json").read_bytes())
            assert pair["frontend"] == hashlib.sha256(native).hexdigest() and pair["backend"] is None
            wire += member("oci-root/cold-docker", (ticket / "verify-devcontainer-compose.sh").read_bytes(), 0o100755)
            if args.devcontainer_cli is not None:
                official = args.devcontainer_cli.read_bytes()
                pin = json.loads((ticket / "devcontainer-cli-pin.json").read_bytes())
                assert b64encode(hashlib.sha512(official).digest()).decode() == pin["sha512"]
                wire += member("oci-root/cold-devcontainer.tgz", official, 0o100644)
                wire += member("oci-root/cold-declared", (ticket / "verify-devcontainer-lifecycle.sh").read_bytes(), 0o100755)
                if args.replay_terminal_hooks:
                    wire += member("oci-root/cold-replay-hooks", b"", 0o100644)
                if args.terminal_hook_bodies:
                    wire += member("oci-root/cold-replay-hooks", b"", 0o100644)
                    wire += member("oci-root/cold-hook-bodies", b"", 0o100644)
                if args.postcreate_only:
                    wire += member("oci-root/cold-postcreate-only", b"", 0o100644)
                if args.repair_interrupted_rustup:
                    failure = artifacts / "linux-devcontainer-lifecycle-g215-native-postcreate-fresh-serial.log"
                    assert failure.is_file() and not failure.is_symlink() and failure.stat().st_size <= 16 * 1024**2
                    observed = failure.read_text(errors="replace")
                    assert revision in observed and "failed to install component: 'rust-std-aarch64-unknown-linux-gnu', detected conflict:" in observed
                    wire += member("oci-root/cold-repair-rustup", b"", 0o100644)
                if args.rustup_provider_probe:
                    bootstrap = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap"
                    source = (bootstrap / "🐚️.sh").read_text()
                    pin_field = source[source.index("pin_field() {"):source.index("host_pin() {")]
                    recovery = source[source.index("rustup_attempt_toolchain() {"):source.index("unpack_tar_xz() {")]
                    pins = (bootstrap / "🧬️schema/🔣️.json").read_text().splitlines()
                    contract, = (line for line in pins if '"RustupInstallation":' in line)
                    payload = (pin_field + recovery + "RUSTUP_ATTEMPT_POLICY=" + shlex.quote(contract) + "\n"
                               + (ticket / "verify-linux-rustup-provider.sh").read_text()).encode()
                    print(f"Linux Rustup provider probe input SHA-256 {hashlib.sha256(payload).hexdigest()}", flush=True)
                    wire += member("oci-root/cold-rustup-provider", payload, 0o100644)
                if args.f3d_provider_probe:
                    lifecycle = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🐳️containers/🔁️lifecycle"
                    payload = io.BytesIO()
                    with tarfile.open(fileobj=payload, mode="w") as archive:
                        for path, name in ((lifecycle / "🟦️.ts", "lifecycle.ts"), (lifecycle / "📦️f3d-policy.json", "f3d-policy.json"),
                                           (ticket / "verify-linux-f3d-provider.sh", "probe.sh")):
                            data = path.read_bytes()
                            entry = tarfile.TarInfo(name)
                            entry.size = len(data)
                            archive.addfile(entry, io.BytesIO(data))
                            print(f"Linux F3D provider {name} SHA-256 {hashlib.sha256(data).hexdigest()}", flush=True)
                    wire += member("oci-root/cold-f3d-provider.tar", payload.getvalue(), 0o100644)

            wire += member("oci-root/cold-native", b"", 0o40755)
            wire += member("oci-root/cold-native/repo", native, 0o100755)
            if args.rooted_probe is not None:
                probe = args.rooted_probe.read_bytes()
                assert probe.startswith(b"\x7fELF\x02\x01") and probe[18:20] == b"\xb7\x00"
                assert hashlib.sha256(probe).hexdigest() == args.rooted_probe_sha
                wire += member("oci-root/cold-native/rooted-probe", probe, 0o100755)
            for name in ("current.json", "pair.json"):
                content = (publication / name).read_bytes()
                assert 0 < len(content) <= 16384
                wire += member("oci-root/cold-native/" + name, content, 0o100644)
        if receipt is not None:
            wire += member("oci-root/cold-source.json", receipt, 0o100644)
            wire += member("oci-root/cold-source-id", revision.encode(), 0o100644)
            wire += member("oci-root/cold-source-verify.mjs", (ticket / "verify-linux-source.mjs").read_bytes(), 0o100644)
            if args.phase == "audit":
                wire += member("oci-root/cold-ui-verify.mjs", (ticket / "verify-linux-ui-inputs.mjs").read_bytes(), 0o100644)
                if args.pause_test is not None:
                    binary = args.pause_test.read_bytes()
                    assert binary.startswith(b"\x7fELF") and binary[18:20] == b"\xb7\x00"
                    wire += member("oci-root/cold-pause-check", binary, 0o100755)
            for path, target in (("verify-linux-limits.sh", "cold-limits"), ("limits-probe-paths", "cold-limits-paths")):
                if (ticket / path).is_file():
                    wire += member("oci-root/" + target, (ticket / path).read_bytes(), 0o100644)
    stream.write(gzip.compress(wire + member("TRAILER!!!", b"", 0), compresslevel=2, mtime=0))

modloop = artifacts / "linux-pristine" / "modloop.raw" if args.release or args.phase in ("audit", "docker") else scratch / "modloop.raw"
if not modloop.is_file():
    with tarfile.open(boot / "alpine-netboot-3.24.4-aarch64.tar.gz", "r:gz") as archive:
        row = archive.getmember("boot/modloop-virt")
        assert row.isfile() and row.size <= 32 * 1024**2
        with archive.extractfile(row) as source, modloop.open("xb") as output:
            shutil.copyfileobj(source, output)
            output.write(bytes(-row.size % 512))
disk = scratch / "data.raw"
if args.resume_seed is not None or args.resume_docker:
    assert disk.is_file() and not disk.is_symlink()
    initial = 32 * 1024**3
    requested = args.docker_size_gib * 1024**3
    existing = disk.stat().st_size
    assert existing == initial or (args.native_docker_fallback and initial < existing <= requested)
    if args.resume_docker:
        recorded = (scratch / "source.sha256").read_text().strip()
        assert recorded in (revision, args.previous_docker_source)
    if existing < requested:
        assert args.native_docker_fallback and recorded == revision and not production_active()
        if not physical_disk_safe():
            raise SystemExit(75)
        with disk.open("r+b") as stream:
            stream.truncate(requested)
        print(f"Expanded private guest disk logically to {args.docker_size_gib} GiB", flush=True)
else:
    with disk.open("wb") as stream:
        stream.truncate(1024**2 if args.phase == "audit" else 32 * 1024**3)
    if args.phase == "docker":
        (scratch / "source.sha256").write_text(revision + "\n")
serial = scratch / "serial.log"
serial.write_bytes(b"")
command = [boot / "vfkit", "--cpus", "2", "--memory", str(args.memory), "--kernel", boot / "Image", "--initrd", initrd,
           "--kernel-cmdline", f"console=hvc0 rdinit=/cold-init panic=-1 semio.cold={args.phase} semio.resume={args.resume_seed or ''} semio.resume_docker={int(args.resume_docker)} semio.docker_size_gib={args.docker_size_gib} semio.compiler_memory={args.compiler_memory or ''}", "--device", f"virtio-serial,logFilePath={serial}",
           "--device", "virtio-rng", "--device", f"virtio-fs,sharedDir={view},mountTag=checkout",
           "--device", f"virtio-blk,path={disk}", "--device", f"virtio-blk,path={modloop},readonly"]
if args.phase in ("seed", "install", "docker"):
    command += ["--device", "virtio-net,nat"]
if release_output is not None:
    command += ["--device", f"virtio-fs,sharedDir={release_output},mountTag=release-output"]
source_deny = f"(require-all (subpath {json.dumps(str(root), ensure_ascii=False)}) (require-not (subpath {json.dumps(str(scratch.resolve()), ensure_ascii=False)})))"
view_deny = f" (deny file-write* (subpath {json.dumps(str(view), ensure_ascii=False)}))" if view != root else ""
sandbox = ["/usr/bin/sandbox-exec", "-p", f"(version 1) (allow default) (deny file-write* {source_deny}){view_deny}"]
if not physical_disk_safe():
    raise SystemExit(75)
if production_active():
    raise SystemExit("The production container run received admission")
if args.resume_docker and recorded != revision:
    with tempfile.NamedTemporaryFile(mode="w", prefix="source.", dir=scratch, delete=False) as marker:
        state = Path(marker.name)
        try:
            marker.write(revision + "\n")
            marker.close()
            state.replace(scratch / "source.sha256")
        finally:
            state.unlink(missing_ok=True)
with (scratch / "virtualizer.log").open("wb") as output:
    task = subprocess.Popen([*sandbox, *command], cwd=scratch, stdout=output, stderr=subprocess.STDOUT)
    deadline = time.monotonic() + args.timeout
    stop = None
    try:
        while task.poll() is None:
            if production_active():
                stop = 125
                break
            if time.monotonic() >= deadline:
                stop = 124
                break
            if not physical_disk_safe():
                stop = 75
                break
            time.sleep(2)
    finally:
        if task.poll() is None:
            task.terminate()
            try:
                task.wait(20)
            except subprocess.TimeoutExpired:
                task.kill()
                task.wait()
status = task.returncode
report = serial.read_text(errors="replace")
print("Guest exit", status)
print("\n".join(report.splitlines()[-24:]))
if status != 0:
    print((scratch / "virtualizer.log").read_text(errors="replace")[-4000:])
expected = "RELEASE" if args.release else {"mount":"MOUNTS", "audit":"AUDIT", "seed":"SEED", "install":"INSTALL", "docker":"DOCKER"}[args.phase]
if args.devcontainer_cli is not None:
    expected = "DEVCONTAINER"
    if args.replay_terminal_hooks:
        expected = "DEVCONTAINER_TERMINAL_HOOKS"
    if args.terminal_hook_bodies:
        expected = "DEVCONTAINER_TERMINAL_HOOK_BODIES"
    if args.postcreate_only:
        expected = "DEVCONTAINER_POSTCREATE"
    if args.rustup_provider_probe:
        expected = "DEVCONTAINER_RUSTUP_PROVIDER"
    if args.f3d_provider_probe:
        expected = "DEVCONTAINER_F3D_PROVIDER"
if stop is not None:
    print("Guest harness stopped on " + {75: "source backing disk floor", 124: "elapsed timeout", 125: "production admission"}[stop])
    raise SystemExit(stop)
if status != 0:
    raise SystemExit(status if status > 0 else 128 - status)
if f"SEMIO_LINUX_PRISTINE_{expected}_PASS" not in report:
    raise SystemExit(f"Guest exited without the {expected} verification receipt")


if release_output is not None:
    receipt = release_output / "release-source.json"
    executable = release_output / "repo"
    assert receipt.is_file() and not receipt.is_symlink() and 0 < receipt.stat().st_size <= 8192
    assert executable.is_file() and not executable.is_symlink() and executable.stat().st_nlink == 1
    facts = json.loads(receipt.read_bytes())
    with executable.open("rb") as binary:
        header = binary.read(20)
        assert header[:7] == b"\x7fELF\x02\x01\x01" and header[18:20] == b"\xb7\x00"
        binary.seek(0)
        digest = hashlib.file_digest(binary, "sha256").hexdigest()
    assert facts["binary"] == {"name": "repo", "sha256": digest, "bytes": executable.stat().st_size}
    for name, expected in (("source.rows", facts["source"]), ("cargo-observation.json", facts["observation"])):
        artifact = release_output / name
        assert artifact.is_file() and not artifact.is_symlink() and 0 < artifact.stat().st_size <= 256 * 1024**2
        with artifact.open("rb") as stream:
            assert hashlib.file_digest(stream, "sha256").hexdigest() == expected
    observed = json.loads((release_output / "observed-verifier.json").read_bytes())
    snapshot = json.loads((release_output / "source.json").read_bytes())
    assert observed["source"] == snapshot["digest"] == facts["source"]
    assert observed["binary"] == digest and observed["observation"] == facts["observation"]
    for exported, source in (("cargo-manifest.toml", observed["manifest"]), ("cargo-lock.toml", "Cargo.lock"),
                             ("cargo-config.toml", ".cargo/config.toml"), ("rust-toolchain.toml", "rust-toolchain.toml")):
        material = release_output / exported
        assert material.is_file() and not material.is_symlink() and 0 < material.stat().st_size <= 8 * 1024**2
        with material.open("rb") as stream:
            assert hashlib.file_digest(stream, "sha256").hexdigest() == observed["materials"][source]
    install = release_output / "installation.log"
    assert install.is_file() and not install.is_symlink() and 0 < install.stat().st_size <= 2 * 1024**2
    transcript = install.read_text()
    assert "SEMIO_LINUX_PRISTINE_RELEASE_INSTALL_PASS" in transcript.splitlines()
    identity, = [json.loads(line) for line in transcript.splitlines() if line.startswith('{"physical":')]
    receipt_digest = hashlib.sha256(receipt.read_bytes()).hexdigest()
    assert identity["source"] == facts["source"] and identity["binary"] == digest and identity["receiptDigest"] == receipt_digest
    print(json.dumps({"publication": str(release_output), "source": facts["source"], "binary": digest,
                      "receipt": receipt_digest, "manifest": observed["manifest"], "installed": identity["physical"]}), flush=True)
