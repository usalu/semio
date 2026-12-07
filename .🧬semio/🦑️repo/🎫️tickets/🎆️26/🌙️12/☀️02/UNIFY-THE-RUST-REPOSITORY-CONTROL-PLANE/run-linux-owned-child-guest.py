"""🐧 Run the exact admitted-child Rust tests in a disconnected ARM64 Linux guest."""
import gzip
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import time

TICKET = Path(__file__).resolve().parent
WORKSPACE = Path.cwd()
GENERATED = TICKET / "🗑️generated"
GUEST = GENERATED / "linux-guest"
ROUTES = GENERATED / "routes"
TARGET = "aarch64-unknown-linux-musl"
PACKAGE = "semio-framework-process-owned-child"
PROCESS = WORKSPACE / "🧰️framework/🔨️modules/🏃️process"
OWNER = PROCESS / "🪓️termination"
MEMORY = 768
PROBE = b"""#!/bin/sh
set -eu
trap '/bin/busybox poweroff -f' EXIT
/bin/busybox mkdir -p /proc /sys /tmp /dev
if ! test -c /dev/null; then /bin/busybox mount -t devtmpfs devtmpfs /dev; fi
test -c /dev/null
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t sysfs sysfs /sys
/bin/busybox ip link set lo up
test -r /proc/self/stat
set -- /sys/class/net/*
test "$#" -eq 1
test "$1" = /sys/class/net/lo
printf 'SEMIO_OWNED_CHILD_LINUX_ENV '
/bin/busybox uname -smr
export SEMIO_TEST_ARTIFACT_DIR=/tmp
/owned-child-tests admitted::tests --nocapture --test-threads=1
echo SEMIO_OWNED_CHILD_LINUX_PASS
"""

def digest(path):
    with path.open("rb") as source:
        hasher = hashlib.sha256()
        for block in iter(lambda: source.read(1024 * 1024), b""):
            hasher.update(block)
    return hasher.hexdigest()

def witness(paths):
    return {str(path): digest(path) for path in paths}

def newc(name, content, mode, inode):
    name = name.encode() + b"\0"
    fields = (inode, mode, 0, 0, 1, 0, len(content), 0, 0, 0, 0, len(name), 0)
    header = b"070701" + b"".join(f"{field:08x}".encode() for field in fields)
    prefix = header + name
    return prefix + bytes((-len(prefix)) % 4) + content + bytes((-len(content)) % 4)

def static_arm64_elf(executable):
    assert executable[:7] == b"\x7fELF\x02\x01\x01"
    assert struct.unpack_from("<H", executable, 18)[0] == 183
    offset = struct.unpack_from("<Q", executable, 32)[0]
    entry_size, count = struct.unpack_from("<HH", executable, 54)
    types = {struct.unpack_from("<I", executable, offset + index * entry_size)[0] for index in range(count)}
    assert 1 in types and 3 not in types, "Expected loadable ARM64 ELF without an interpreter"

def main():
    grant = os.environ.get("SEMIO_HOST_CAPACITY_GRANT")
    plan = json.loads(os.environ.get("SEMIO_HOST_CAPACITY_PLAN", "{}"))
    assert grant and plan.get("id") == grant and plan.get("memoryMegabytes", 0) >= MEMORY + 256
    cargo = Path(os.environ["SEMIO_CROSS_CARGO"])
    linker = Path(os.environ["CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER"])
    cases = {
        "custody": ("admitted-child-disconnected-linux", PACKAGE, "admitted::tests", 3, ["interrupt", "preempt", "exit-7"]),
        "supplemental": ("supplemental-paid-linux", "semio-framework-capacity-run-admission", "supplemental_booking_charges", 1, ["supplemental-booking"]),
        "package-lookup": ("package-lookup-linux", "semio-framework-tool-registry", "wide_package_lookup_preserves_command_and_search_order", 1, ["early-hit", "last-hit", "missing", "missing-interpreter"]),
        "held-pins": ("held-pins-linux", "semio-framework-tool-registry", "a_pin_inventory_reads_distinct_files", 1, ["held-checkout", "inside-alias", "outside-alias", "new-inventory"]),
        "record-length": ("opened-record-linux", "semio-framework-filesystem-workspace", "opened_record_length_matches", 1, ["unchanged", "empty-growth", "chunk-boundary-growth"]),
        "base-credit": ("nested-credit-linux", "semio-framework-capacity-ledger", "nested_holders_share_one_physical_credit", 1, ["nested-holder-credit", "concurrent-roster-change", "credit-after-retirement"]),
        "lease": ("lease-duplicate-linux", "semio-framework-physical-lock", "duplicated_descriptor", 1, ["owner-release-with-live-duplicate"]),
        "forest": ("footprint-union-linux", "semio-framework-capacity-estimates", "outcome::footprint::tests", 3, ["overlapping-roots", "live-siblings", "creator-birth-order"]),
    }
    mode, = sys.argv[1:] or ["custody"]
    name, package, test_filter, tests, modes = cases[mode]
    probe = PROBE.replace(b"admitted::tests", test_filter.encode())
    owners = [
        OWNER / "📦️packages/🦀️rust/Cargo.toml", OWNER / "🦀️.rs", OWNER / "🧬️schema/🔣️.json",
        OWNER / "🎟️admitted/🦀️.rs", OWNER / "🎟️admitted/🐧️unix/🦀️.rs",
        OWNER / "🎟️admitted/🧪️tests/🦀️.rs", PROCESS / "🏗️build/📜️run-record/🧵️tee/🦀️.rs",
    ]
    if mode == "supplemental":
        source = PROCESS / "🏗️build/🌡️host-capacity/🎫️gate/🚪️selection"
        owners = [WORKSPACE / path for path in (TICKET / "supplemental-rust-materials.txt").read_text().splitlines()]
        owners += [source / "📦️packages/🦀️rust/Cargo.toml", source / "🧪️tests/policy-sized.rs",
                   source / "🧪️tests/supplemental-paid.json"]
    if mode == "base-credit":
        capacity = PROCESS / "🏗️build/🌡️host-capacity"
        gate = capacity / "🎫️gate"
        owners = [gate / name for name in ["📦️packages/🦀️rust/Cargo.toml", "🦀️.rs", "📜️receipt/🦀️.rs", "📜️receipt/🧪️tests/🦀️.rs", "📎️attachments/🦀️.rs", "📎️attachments/ownership.rs"]]
        owners += [capacity / "🧪️tests/🚪️gate/nested-base-credit.json", PROCESS / "🔒️leases/📁️physical/🦀️.rs", PROCESS / "🔖️identity/🌿️lineage/🦀️.rs"]
    if mode == "lease":
        source = PROCESS / "🔒️leases/📁️physical"
        owners = [source / "📦️packages/🦀️rust/Cargo.toml", source / "🦀️.rs", source / "🧪️tests/🧫️fixtures/duplicate-descriptor.txt"]
    if mode == "forest":
        source = PROCESS / "🏗️build/🌡️host-capacity/📐️estimates"
        owners = [source / "📦️packages/🦀️rust/Cargo.toml", source / "🦀️.rs", source / "✍️outcome/🦀️.rs",
                  source / "✍️outcome/footprint.rs", source / "✍️outcome/🧪️tests/footprint-union.json", source / "✍️outcome/🧪️tests/creator-birth.json"]
    if mode in ("held-pins", "record-length"):
        filesystem = WORKSPACE / "🧰️framework/🔨️modules/📁️filesystem/📝️workspace"
        owners = [filesystem / entry for entry in ["📦️packages/🦀️rust/Cargo.toml", "🦀️.rs", "📖️read/🦀️.rs"]]
        if mode == "held-pins":
            tools = PROCESS / "🧰️tools"
            owners.extend(tools / entry for entry in ["📖️registry/📦️packages/🦀️rust/Cargo.toml", "📖️registry/🦀️.rs", "📌️pin/🦀️.rs", "📌️pin/🧪️tests/checkout.json", "📌️pin/🧪️tests/🦀️.rs"])
        else:
            owners.extend([filesystem / "🧪️tests/🦀️.rs", filesystem / "🧪️tests/physical-read.json", WORKSPACE / "🧰️framework/Cargo.toml", WORKSPACE / "🧰️framework/Cargo.lock"])
    if mode == "package-lookup":
        tools = PROCESS / "🧰️tools"
        owners = [tools / entry for entry in [
            "📖️registry/📦️packages/🦀️rust/Cargo.toml", "📖️registry/🦀️.rs", "🔣️.json", "📌️pin/🦀️.rs",
            "🔎️resolve/🦀️.rs", "🔎️resolve/package-roots.rs", "🧪️tests/🔎️resolve/🦀️.rs", "🧪️tests/🔎️resolve/package-roots.json",
        ]]
    materials = witness([
        WORKSPACE / "Cargo.toml", WORKSPACE / "Cargo.lock", WORKSPACE / ".cargo/config.toml", *owners,
        cargo, cargo.with_name("rustc"), linker, TICKET / "verify-native.py", Path(__file__),
        GUEST / "vfkit", GUEST / "Image", GUEST / "initramfs",
    ])
    build = name + "-witnessed"
    subprocess.run([sys.executable, TICKET / "verify-native.py", build, "test", "--locked",
                    "--target=" + TARGET, "--no-run", "--message-format=json", "-p", package, "--lib",
                    *(["--features=pins"] if mode == "held-pins" else ["--features=resolve"] if mode == "package-lookup" else [])],
                   env=dict(os.environ, SEMIO_TICKET_MANIFEST="🧰️framework/Cargo.toml") if mode == "record-length" else None, check=True)
    log = GENERATED / (build + ".log")
    rows = [json.loads(line) for line in log.read_text().splitlines() if line.startswith("{")]
    artifact, = [Path(row["executable"]) for row in rows
                 if row["reason"] == "compiler-artifact" and row.get("executable")
                 and row["target"]["name"] == package.replace("-", "_")]
    executable = artifact.read_bytes()
    static_arm64_elf(executable)
    sha256 = hashlib.sha256(executable).hexdigest()
    frozen = GENERATED / "cs" / (name + "-" + sha256[:12]) / "test"
    frozen.parent.mkdir(parents=True, exist_ok=True)
    if not frozen.exists():
        shutil.copy2(artifact, frozen)
    assert digest(frozen) == sha256
    archive = (newc("probe", probe, 0o100755, 1)
               + newc("owned-child-tests", executable, 0o100755, 2)
               + newc("TRAILER!!!", b"", 0, 3))
    with tempfile.TemporaryDirectory(prefix="child-vm-", dir=GENERATED) as scratch:
        root = Path(scratch)
        base = (GUEST / "initramfs").read_bytes()
        initrd = root / "initrd"
        initrd.write_bytes(base + bytes((-len(base)) % 4) + gzip.compress(archive, compresslevel=2, mtime=0))
        receipt = {"version": 1, "target": TARGET, "sha256": sha256, "executable": str(frozen),
                   "checkoutInputs": materials, "initrdSha256": digest(initrd), "grant": grant,
                   "memoryMegabytes": MEMORY, "networkDevices": 0, "guestCpus": 1}
        serial_path = root / "serial"
        started = time.monotonic()
        command = [str(GUEST / "vfkit"), "--cpus", "1", "--memory", str(MEMORY),
                   "--kernel", str(GUEST / "Image"), "--initrd", str(initrd),
                   "--kernel-cmdline", "console=hvc0 rdinit=/probe panic=-1",
                   "--device", "virtio-serial,logFilePath=" + str(serial_path)]
        try:
            run = subprocess.run(command, cwd=root, capture_output=True, timeout=90)
        finally:
            serial = serial_path.read_text(encoding="utf-8", errors="replace") if serial_path.exists() else ""
            (ROUTES / (name + "-serial.log")).write_text(serial)
        (ROUTES / (name + "-virtualizer.log")).write_bytes(run.stdout + run.stderr)
        receipt["guestSeconds"] = time.monotonic() - started
    assert witness(map(Path, materials)) == materials and digest(frozen) == sha256
    assert run.returncode == 0 and "SEMIO_OWNED_CHILD_LINUX_PASS" in serial, serial[-6000:]
    kernel = re.search(r"SEMIO_OWNED_CHILD_LINUX_ENV (Linux [^\r\n]+ aarch64)", serial)
    assert kernel and re.search(rf"test result: ok[.] {tests} passed; 0 failed", serial), serial[-6000:]
    receipt.update(virtualizerExit=run.returncode, kernel=kernel[1], procMounted=True,
                   loopbackOnly=True, testsPassed=tests, modes=modes,
                   serialSha256=digest(ROUTES / (name + "-serial.log")))
    (ROUTES / (name + ".json")).write_text(json.dumps(receipt, indent=2, ensure_ascii=False) + "\n")
    print(json.dumps({key: receipt[key] for key in ("sha256", "kernel", "testsPassed", "modes", "guestSeconds")}, indent=2))

if __name__ == "__main__":
    main()
