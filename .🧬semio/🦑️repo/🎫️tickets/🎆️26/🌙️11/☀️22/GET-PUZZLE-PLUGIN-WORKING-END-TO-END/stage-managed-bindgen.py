"""🧪 Stage and exercise the real pinned CLI with the driver's reduced-memory Walrus."""

import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import sys

root = Path.cwd()
ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
old = generated / "bindgen-memory"
stage = generated / "bindgen-shared-lock"
registry = root / ".cache/b/r/m/cargo/home/registry/src"
toolchain = root / ".cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin"
suffix = ".exe" if os.name == "nt" else ""
stock = root / ".cache/b/r/m/cargo/home/bin" / f"wasm-bindgen{suffix}"
candidate = stage / "target/release" / f"wasm-bindgen{suffix}"
options = ["--typescript", "--target", "web", "--out-name", "semio_puzzle"]


def run(command, **kwargs):
    print("Running", *map(str, command), flush=True)
    subprocess.run(list(map(str, command)), check=True, **kwargs)


def prepare():
    if stage.exists():
        raise SystemExit(f"Refusing to overwrite {stage}")
    candidates = list(registry.glob("*/wasm-bindgen-cli-0.2.129"))
    assert len(candidates) == 1, candidates
    stage.mkdir(parents=True)
    shutil.copytree(old / "walrus", stage / "walrus")
    shutil.copytree(old / "src", stage / "src")
    shutil.copytree(candidates[0], stage / "cli")
    shutil.copy2(old / "Cargo.lock", stage / "Cargo.lock")
    manifest = (old / "Cargo.toml").read_text()
    assert manifest.count("[workspace]") == 1
    (stage / "Cargo.toml").write_text(manifest.replace("[workspace]", '[workspace]\nmembers = ["cli"]', 1))
    cli_manifest = (stage / "cli/Cargo.toml").read_text()
    assert '[workspace]' not in cli_manifest and '[patch.crates-io]' not in cli_manifest
    cli = stage / "cli/src/wasm_bindgen.rs"
    source = cli.read_text()
    before = "    b.generate(&args.out_dir)"
    assert source.count(before) == 1
    after = ('    eprintln!("Generating browser bindings");\n'
             '    let mut output = b.generate_output()?;\n'
             '    eprintln!("Emitting browser bindings");\n'
             '    output.emit(&args.out_dir)?;\n'
             '    eprintln!("Finished browser bindings");\n'
             '    Ok(())')
    cli.write_text(source.replace(before, after, 1))
    print(f"Staged {stage}; CLI parser and option assignment remain intact")


def build():
    env = {**os.environ, "CARGO_HOME": str(root / ".cache/b/r/m/cargo/home"),
           "RUSTC": str(toolchain / f"rustc{suffix}"), "RUSTC_WRAPPER": "",
           "CARGO_BUILD_BUILD_DIR": str(stage / "build"), "CARGO_TARGET_DIR": str(stage / "target")}
    run(["repo", "capacity", "run", "--memory=3584", "--", toolchain / f"cargo{suffix}",
         "build", "--offline", "--release", "--workspace", "--bin", "wasm-bindgen",
         "--bin", "puzzle-bindgen-memory-probe"], cwd=stage, env=env)


def environment():
    env = {key: value for key, value in os.environ.items() if not key.startswith("WASM_BINDGEN_")}
    env["RAYON_NUM_THREADS"] = "1"
    return env


def bind(binary, source, output, memory, *flags):
    run(["repo", "capacity", "run", f"--memory={memory}", "--", binary, source,
         "--out-dir", output, *options, *flags], env=environment())


def without_producers(data):
    assert data[:8] == b"\0asm\x01\0\0\0"
    def uint(offset):
        value = shift = 0
        while True:
            byte = data[offset]
            offset += 1
            value |= (byte & 127) << shift
            if byte < 128:
                return value, offset
            shift += 7
            assert shift < 35
    output = bytearray(data[:8])
    producers = []
    offset = 8
    while offset < len(data):
        start = offset
        section = data[offset]
        size, body = uint(offset + 1)
        end = body + size
        assert end <= len(data)
        if section == 0:
            name_size, name = uint(body)
            assert name + name_size <= end
            if data[name:name + name_size] == b"producers":
                producers.append(data[start:end])
                offset = end
                continue
        output.extend(data[start:end])
        offset = end
    return bytes(output), producers


def fixture():
    def version(binary):
        output = subprocess.check_output(["repo", "capacity", "run", "--memory=256", "--", str(binary), "--version"])
        return output.rstrip().splitlines()[-1]
    assert version(stock) == version(candidate) == b"wasm-bindgen 0.2.129"
    source = old / "fixture.wasm"
    assert source.is_file()
    baseline, actual = stage / "fixture-stock", stage / "fixture-candidate"
    assert not baseline.exists() and not actual.exists()
    bind(stock, source, baseline, 768)
    bind(candidate, source, actual, 768)
    files = sorted(path.relative_to(baseline) for path in baseline.rglob("*") if path.is_file())
    assert len(files) == 4 and files == sorted(path.relative_to(actual) for path in actual.rglob("*") if path.is_file())
    for path in files:
        left, right = (baseline / path).read_bytes(), (actual / path).read_bytes()
        if left != right:
            assert path.suffix == ".wasm", path
            clean_left, producer_left = without_producers(left)
            clean_right, producer_right = without_producers(right)
            assert clean_left == clean_right and producer_left and producer_right, path
            print(f"Normal output differs only in producers section: {path}; "
                  f"stock={hashlib.sha256(b''.join(producer_left)).hexdigest()} "
                  f"candidate={hashlib.sha256(b''.join(producer_right)).hexdigest()}", flush=True)
    compact_stock, compact_candidate = stage / "fixture-stock-no-producers", stage / "fixture-candidate-no-producers"
    assert not compact_stock.exists() and not compact_candidate.exists()
    bind(stock, source, compact_stock, 768, "--remove-producers-section")
    bind(candidate, source, compact_candidate, 768, "--remove-producers-section")
    assert files == sorted(path.relative_to(compact_stock) for path in compact_stock.rglob("*") if path.is_file())
    assert files == sorted(path.relative_to(compact_candidate) for path in compact_candidate.rglob("*") if path.is_file())
    for path in files:
        assert (compact_stock / path).read_bytes() == (compact_candidate / path).read_bytes(), path
    (stage / "fixture-ok").write_text(hashlib.sha256(candidate.read_bytes()).hexdigest())
    print("Pinned CLI and candidate agree on four fixture files with producer metadata removed", flush=True)


def full(source, output=stage / "prototype-package"):
    source = Path(source).resolve(strict=True)
    output = Path(output).resolve()
    assert output.is_relative_to(generated) and not output.exists(), output
    assert (stage / "fixture-ok").read_text() == hashlib.sha256(candidate.read_bytes()).hexdigest(), "Candidate fixture proof is absent or stale"
    before = hashlib.file_digest(source.open("rb"), "sha256").hexdigest()
    print(f"Input SHA-256 {before}", flush=True)
    bind(candidate, source, output, 5700)
    after = hashlib.file_digest(source.open("rb"), "sha256").hexdigest()
    assert before == after, "Input changed during binding"
    print(f"Stable input SHA-256 {after}", flush=True)


if __name__ == "__main__":
    commands = {"prepare": prepare, "build": build, "fixture": fixture}
    if len(sys.argv) == 2 and sys.argv[1] in commands:
        commands[sys.argv[1]]()
    elif len(sys.argv) in (3, 4) and sys.argv[1] == "bind":
        full(*sys.argv[2:])
    else:
        raise SystemExit("usage: stage-managed-bindgen.py prepare|build|fixture | bind CORE.wasm [OUTPUT]")
