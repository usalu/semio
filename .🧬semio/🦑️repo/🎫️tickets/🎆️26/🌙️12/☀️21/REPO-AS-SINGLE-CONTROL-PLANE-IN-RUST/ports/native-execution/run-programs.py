#!/usr/bin/env python3
"""⏱️ Runs the test programs of one `cargo test --no-run --message-format=json` one after another, each with a time limit; a program over the limit is sampled and ended: python3 -I run-programs.py <cargo messages> <log folder> [--limit seconds] [--floor KiB] [-- arguments of the test programs]"""
import json, os, re, shutil, signal, subprocess, sys, time
from pathlib import Path

words = sys.argv[1:]
rest = words[words.index("--") + 1:] if "--" in words else []
words = words[:words.index("--")] if "--" in words else words
option = lambda name, default: int(words[words.index(name) + 1]) if name in words else default
messages, logs, limit, floor = Path(words[0]), Path(words[1]), option("--limit", 300), option("--floor", 0)
logs.mkdir(parents=True, exist_ok=True)
rows = [row for row in (json.loads(line) for line in messages.read_text("utf-8").splitlines() if line.startswith("{")) if row.get("reason") == "compiler-artifact" and row.get("executable")]
programs = [row for row in rows if row["profile"]["test"]]
binaries = {(row["manifest_path"], row["target"]["name"]): row["executable"] for row in rows if not row["profile"]["test"] and "bin" in row["target"]["kind"]}
sysroot = subprocess.run([os.environ.get("RUSTC", "rustc"), "--print", "sysroot"], capture_output=True, text=True).stdout.strip()


def group(process, number):
    try: os.killpg(process.pid, number)
    except (ProcessLookupError, PermissionError): pass


def run(row):
    manifest, name, program = Path(row["manifest_path"]), row["target"]["name"], row["executable"]
    label = f"{row['target']['kind'][0]}-{name}-{Path(program).name.rsplit('-', 1)[-1][:6]}"
    log = logs / f"{label}.log"
    environment = {**os.environ, "CARGO_MANIFEST_DIR": str(manifest.parent), "CARGO_MANIFEST_PATH": str(manifest), "CARGO_PKG_NAME": re.split(r"[#@]", row["package_id"])[-2] if "@" in row["package_id"] else name}
    environment["DYLD_FALLBACK_LIBRARY_PATH"] = os.pathsep.join([str(Path(program).parent), f"{sysroot}/lib", str(Path.home() / "lib"), "/usr/local/lib", "/usr/lib"])
    environment.update({f"CARGO_BIN_EXE_{binary}": path for (owner, binary), path in binaries.items() if owner == str(manifest)})
    start, state = time.monotonic(), ""
    with log.open("wb") as output:
        process = subprocess.Popen([program, *rest], cwd=manifest.parent, env=environment, stdin=subprocess.DEVNULL, stdout=output, stderr=subprocess.STDOUT, start_new_session=True)
        try:
            while process.poll() is None:
                if time.monotonic() - start > limit: state = f"over {limit} s"
                elif shutil.disk_usage(messages.parent).free // 1024 < floor: state = "disk floor"
                if state: break
                time.sleep(0.2)
            if state and shutil.which("sample"):
                subprocess.run(["sample", str(process.pid), "3", "-file", str(logs / f"{label}.sample.txt")], capture_output=True, timeout=60)
        finally:
            if process.poll() is None:
                group(process, signal.SIGTERM)
                try: process.wait(10)
                except subprocess.TimeoutExpired: pass
            group(process, signal.SIGKILL)
            process.wait()
    text = log.read_text("utf-8", "replace")
    started, ended = set(re.findall(r"^test (.+?) has been running", text, re.M)), set(re.findall(r"^test (.+?) \.\.\. (?:ok|FAILED|ignored)", text, re.M))
    result = (re.findall(r"^test result: (.*?);? finished", text, re.M) or ["no result line"])[-1]
    print(f"{state or ('ok' if process.returncode == 0 else f'rc={process.returncode}')}  {time.monotonic() - start:.1f} s  {label}  {result}", flush=True)
    for line in re.findall(r"^test .*FAILED$", text, re.M): print("   ", line, flush=True)
    for line in sorted(started - ended): print("    still running:", line, flush=True)
    return state, process.returncode == 0


signal.signal(signal.SIGTERM, lambda *_: sys.exit(143))
print(f"{len(programs)} test programs, {limit} s each", flush=True)
bad = not programs
for row in programs:
    state, good = run(row)
    bad |= bool(state) or not good
    if state == "disk floor": print("stopped: disk floor", flush=True); break
sys.exit(bad)
