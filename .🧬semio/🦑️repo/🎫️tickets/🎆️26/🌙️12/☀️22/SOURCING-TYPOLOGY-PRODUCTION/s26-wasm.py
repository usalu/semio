"""🦀️ Compiles the release component of sourcing from S26 with the exact cargo settings of the last accepted release receipt, without disk images, under a memory grant of the machine. usage: python3 s26-wasm.py <log name> [jobs] [describe]; `describe` builds the descriptor emitter of the same receipts instead."""
import json, os, subprocess, sys
home, tree = os.path.expanduser("~"), "/Users/ueli/t/s26"
receipt = json.load(open(f"{home}/.l/3f08/x/p-16c1dec9/m/b/r/semio-cargo-provenance/cargo-unit-provenance-{'cargo-artifacts-QZL4F1' if sys.argv[3:] == ['describe'] else 'release-f56f95d16a1453a3fa25a695145a8baa'}.json"))
arguments, index = [], 0
while index < len(receipt["args"]):
    word = receipt["args"][index].replace(receipt["cwd"], tree)
    if word == "--config" and any(name in receipt["args"][index + 1] for name in ("build.build-dir", "lockfile")): index += 2; continue
    if not (word.startswith("--config=") and "lockfile" in word): arguments.append(word)
    index += 1
bins = f"{home}/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
bun = sorted(os.path.join(home, "Library/Caches/semio/runtimes/bun", name) for name in os.listdir(f"{home}/Library/Caches/semio/runtimes/bun"))[-1]
environment = {**os.environ, "PATH": f"{home}/t/sourcing/shim:{bins}:{bun}:{os.environ['PATH']}", "RUSTC": f"{bins}/rustc", "RUSTC_WRAPPER": "", "CARGO_BUILD_RUSTC_WRAPPER": "", "CARGO_HOME": f"{home}/t/s26-cargo", "CARGO_TARGET_DIR": f"{home}/t/s26-wasm", "CARGO_BUILD_BUILD_DIR": f"{home}/t/s26-wasm/build", "CARGO_BUILD_JOBS": sys.argv[2] if len(sys.argv) > 2 else "5", "SEMIO_BUILD_MODE": "release", "SEMIO_LANGUAGE": "en", "CARGO_TERM_COLOR": "never"}
arguments = ["--message-format=human" if word.startswith("--message-format=") else word for word in arguments]
log = os.path.join(os.path.dirname(os.path.abspath(__file__)), "🗑️generated", f"{sys.argv[1]}.log")
with open(log, "w") as out:
    code = subprocess.run(["repo", "--language=en", "capacity", "run", "--memory=3072", f"--jobs={environment['CARGO_BUILD_JOBS']}", "--", "caffeinate", "-is", "taskpolicy", "-c", "utility", "nice", "-n", "5", f"{bins}/cargo", *arguments], cwd=tree, env=environment, stdout=out, stderr=out).returncode
    out.write(f"EXIT {code}\n")
