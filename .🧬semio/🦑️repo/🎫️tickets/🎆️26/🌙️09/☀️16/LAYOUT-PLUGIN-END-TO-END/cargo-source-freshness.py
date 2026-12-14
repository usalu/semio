#!/usr/bin/env python3
"""Offline Cargo input-freshness and configuration-discovery reproduction."""
import hashlib, json, os, shutil, subprocess, sys
from pathlib import Path

ticket = Path(__file__).resolve().parent
root = ticket / "🗑️generated" / ("cargo-source-freshness-" + str(os.getpid()))
held = root / "held"
outside = root / "outside"
modes = ("discovered", "explicit", "flag")
targets = {name: root / ("target-" + name) for name in (*modes, "cross-root", "cross-outside")}
for directory in (held / "src", held / ".cargo", outside / ".cargo"):
    directory.mkdir(parents=True, exist_ok=True)
(held / "Cargo.toml").write_text('[package]\nname="semio-cargo-freshness-probe"\nversion="0.0.0"\nedition="2021"\n[workspace]\n')
(held / ".cargo" / "config.toml").write_text('[unstable]\nchecksum-freshness = true\n')
(outside / ".cargo" / "config.toml").write_text('[unstable]\nchecksum-freshness = false\n')
source = held / "src" / "main.rs"
old = b'fn main(){println!("old-value");}\n'
new = b'fn main(){println!("new-value");}\n'
assert len(old) == len(new) and old != new
source.write_bytes(old)
stat = source.stat()
env = dict(os.environ, CARGO_NET_OFFLINE="true", CARGO_INCREMENTAL="0", CARGO_BUILD_JOBS="1")
rows = []
def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()
def build(name, phase, manifest=held, working=outside):
    command = ["repo", "tools", "exec", "--cwd=" + str(working), "--light", "cargo", "--"]
    if name == "flag":
        command += ["-Z", "checksum-freshness"]
    if name == "explicit" or name.startswith("cross-"):
        command += ["--config", str(held / ".cargo" / "config.toml")]
    command += ["build", "--offline", "--manifest-path", str(manifest / "Cargo.toml"), "--target-dir", str(targets[name]), "--message-format=json", "-j", "1"]
    print(name + " " + phase, flush=True)
    completed = subprocess.run(command, cwd=ticket, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=35)
    artifacts = []
    for line in completed.stdout.splitlines():
        try:
            row = json.loads(line)
        except json.JSONDecodeError:
            continue
        if row.get("reason") == "compiler-artifact" and row.get("target", {}).get("name") == "semio-cargo-freshness-probe":
            artifacts.append(row)
    if completed.returncode != 0 or len(artifacts) != 1:
        raise RuntimeError(f"{name} {phase}: exit={completed.returncode}, artifacts={len(artifacts)}; " + completed.stdout[-1800:])
    row = artifacts[0]
    executable = Path(row["executable"])
    depfiles = list((targets[name] / "debug" / ".fingerprint").glob("semio-cargo-freshness-probe-*/dep-bin-semio-cargo-freshness-probe"))
    blobs = [path.read_bytes() for path in depfiles]
    path_a = str(root / "workspace-a" / "src" / "main.rs").encode()
    path_b = str(root / "workspace-b" / "src" / "main.rs").encode()
    rows.append({"mode": name, "phase": phase, "fresh": row["fresh"], "binarySha256": digest(executable), "sourceSha256": digest(manifest / "src" / "main.rs"), "fingerprintContainsA": any(path_a in blob for blob in blobs), "fingerprintContainsB": any(path_b in blob for blob in blobs)})
    print(json.dumps(rows[-1], sort_keys=True), flush=True)

error = None
try:
    first, second = root / "workspace-a", root / "workspace-b"
    for directory, content in ((first, old), (second, new)):
        (directory / "src").mkdir(parents=True, exist_ok=True)
        (directory / "Cargo.toml").write_text((held / "Cargo.toml").read_text())
        (directory / "src" / "main.rs").write_bytes(content)
        os.utime(directory / "src" / "main.rs", ns=(stat.st_atime_ns, stat.st_mtime_ns))
        os.utime(directory / "Cargo.toml", ns=(stat.st_atime_ns, stat.st_mtime_ns))
    for name in ("cross-root", "cross-outside"):
        build(name, "workspace-a", first, first if name == "cross-root" else outside)
        build(name, "workspace-b", second, second if name == "cross-root" else outside)
    for name in modes:
        build(name, "initial")
    source.write_bytes(new)
    os.utime(source, ns=(stat.st_atime_ns, stat.st_mtime_ns))
    assert source.stat().st_mtime_ns == stat.st_mtime_ns and source.stat().st_size == len(old)
    for name in modes:
        build(name, "edited")
except (Exception, KeyboardInterrupt) as exc:
    error = str(exc) or type(exc).__name__
finally:
    for target in targets.values():
        shutil.rmtree(target, ignore_errors=True)
    report = ticket / "CARGO-SOURCE-FRESHNESS-2026-12-13.md"
    lines = ["# Cargo Source Freshness", "", "Offline isolated package; same-length source edit with original nanosecond mtime restored. Held config enables checksum freshness; the command cwd is outside that held root and has a local override disabling it. Each mode uses a separate target. Cross-origin modes share one target between same-named workspaces A and B, with same-length, same-mtime but different sources; cross-root runs from each workspace and cross-outside runs from outside both.", "", "Modes: discovered = no explicit held config; explicit = --config held/.cargo/config.toml; flag = -Z checksum-freshness.", "", "Observed artifact rows:", ""]
    lines += ["- " + json.dumps(row, sort_keys=True) for row in rows] if rows else ["- No compiler-artifact rows were obtained."]
    if error:
        lines += ["", "Incomplete: " + error]
    lines += ["", "Only the disposable target directories were removed. The generated fixture source and config remain for inspection; no shared lane or config was changed."]
    report.write_text("\n".join(lines) + "\n")
    print("report=" + str(report), flush=True)
if error:
    sys.exit(1)
