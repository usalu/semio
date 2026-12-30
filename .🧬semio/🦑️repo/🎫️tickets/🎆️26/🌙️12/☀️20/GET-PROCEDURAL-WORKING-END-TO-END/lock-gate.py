"""🚦️ Proves, without compiling anything, that every workspace the build of the components reads resolves with its lock as it stands (`cargo metadata --locked` for the wasm target): the root workspace (descriptor emitter, native transpile), the framework and plugin workspaces (engine and renderer builds), the hub and every flow and playbook extension. All refusals are named at once. A crate that is only not downloaded yet is downloaded, not refused: `--locked` alone keeps the lock untouched.
Usage: python3 lock-gate.py <root of the tree to build, a capture or the live tree>"""
import glob, os, subprocess, sys

here = os.path.dirname(os.path.abspath(__file__))
live = os.path.abspath(os.path.join(here, *[".."] * 7))
tree = os.path.abspath(sys.argv[1])
environment = {**os.environ, "SEMIO_LANGUAGE": "en", "SEMIO_OFFLOAD": "never", "SEMIO_REPO_SELF_REINSTALL": "off"}
workspaces = [".", "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🦀️native-transpile", "🧰️framework", "✏️s", "🌎️hub", *sorted(os.path.relpath(os.path.dirname(path), tree) for pattern in ("✏️s/🔌️plugins/🌊️flow/🧩️extensions/*/Cargo.toml", "✏️s/🔌️plugins/📖️playbook/🧩️extensions/*/Cargo.toml") for path in glob.glob(os.path.join(glob.escape(tree), pattern)))]

refused = []
for folder in workspaces:
    command = ["repo", "cargo", "--store=shared", "--configuration=prototype", "--", "metadata", "--locked", "--format-version", "1", "--filter-platform", "wasm32-wasip2", "--manifest-path", os.path.join(tree, folder, "Cargo.toml")]
    done = subprocess.run(command, cwd=live, env=environment, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True, errors="replace")
    if done.returncode == 0:
        print(f"[lock-gate] resolved {folder}", flush=True)
        continue
    lines = done.stderr.splitlines()
    first = next((place for place, line in enumerate(lines) if line.startswith("error") or "Capacity execution failed" in line), max(len(lines) - 6, 0))
    refused.append((folder, done.returncode))
    print(f"[lock-gate] REFUSED {folder} (exit {done.returncode})\n  " + "\n  ".join(line[:400] for line in lines[first:first + 8]), flush=True)
print(f"[lock-gate] {len(workspaces) - len(refused)} of {len(workspaces)} workspaces resolve with their lock" + ("; refused: " + ", ".join(folder for folder, _ in refused) if refused else ""))
capacity = refused and all(code == 75 for _, code in refused)
sys.exit(75 if capacity else 1 if refused else 0)
