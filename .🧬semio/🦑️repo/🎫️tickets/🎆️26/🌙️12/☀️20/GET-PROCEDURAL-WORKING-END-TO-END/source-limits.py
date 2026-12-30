"""📏️ The source limits of every crate the components and engines compile, before anything compiles: resolves the workspaces of a tree with `cargo metadata --locked` and hands them to source-limits.ts. Exit 1 when a crate of the component closure exceeds a limit.
Usage: python3 source-limits.py <tree>"""
import glob, json, os, subprocess, sys

here = os.path.dirname(os.path.abspath(__file__))
root = os.path.abspath(os.path.join(here, *[".."] * 7))
tree = os.path.abspath(sys.argv[1])
environment = {**os.environ, "SEMIO_LANGUAGE": "en", "SEMIO_OFFLOAD": "never", "SEMIO_REPO_SELF_REINSTALL": "off"}
wasm = "wasm32-wasip2"
extensions = sorted(os.path.relpath(os.path.dirname(path), tree) for pattern in ("✏️s/🔌️plugins/🌊️flow/🧩️extensions/*/Cargo.toml", "✏️s/🔌️plugins/📖️playbook/🧩️extensions/*/Cargo.toml") for path in glob.glob(os.path.join(glob.escape(tree), pattern)))
workspaces = [("🌎️hub", wasm, [["-p", name] for name in ("semio-hub-procedural-component", "semio-hub-flow-component", "semio-hub-playbook-component")]), (".", None, [["-p", "semio-plugin-describe"]]), ("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🦀️native-transpile", None, [["-p", "semio-native-transpile"]]), *((folder, wasm, [["--workspace"]]) for folder in extensions)]
directory = os.path.join(here, "🗑️generated", "source-limits-" + os.path.basename(tree))
os.makedirs(directory, exist_ok=True)
if os.path.samefile(tree, root):
    for stale in glob.glob(os.path.join(glob.escape(directory), "*.json")):
        os.remove(stale)
if True:
    plan = []
    for number, (folder, platform, chosen) in enumerate(workspaces):
        output = os.path.join(directory, f"{number}.json")
        command = ["repo", "cargo", "--store=shared", "--configuration=prototype", "--", "metadata", "--locked", "--format-version", "1", *(["--filter-platform", platform] if platform else []), "--manifest-path", os.path.join(tree, folder, "Cargo.toml")]
        with open(output, "w", encoding="utf-8") as target:
            done = subprocess.run(command, cwd=root, env=environment, stdin=subprocess.DEVNULL, stdout=target, stderr=subprocess.PIPE, text=True, errors="replace")
        text = open(output, encoding="utf-8").read()
        start = text.find('{"packages"')
        if done.returncode or start < 0:
            sys.exit(f"[source-limits] {folder} does not resolve (exit {done.returncode}): {done.stderr[-600:]}")
        open(output, "w", encoding="utf-8").write(text[start:text.rindex("}") + 1])
        selections = []
        for place, selection in enumerate(chosen):
            listed = os.path.join(directory, f"{number}-{place}.tree")
            tree_command = ["repo", "cargo", "--store=shared", "--configuration=prototype", "--", "tree", "--locked", "--manifest-path", os.path.join(tree, folder, "Cargo.toml"), *selection, "-e", "normal,build", "--prefix", "none", "--format", "{p}\t{f}", *(["--target", platform] if platform else [])]
            done = subprocess.run(tree_command, cwd=root, env=environment, stdin=subprocess.DEVNULL, capture_output=True, text=True, errors="replace")
            if done.returncode:
                sys.exit(f"[source-limits] {folder} {' '.join(selection)}: cargo tree failed (exit {done.returncode}): {done.stderr[-600:]}")
            open(listed, "w", encoding="utf-8").write(done.stdout)
            selections.append({"title": " ".join(selection), "tree": listed})
        plan.append({"metadata": output, "platform": platform, "selections": selections})
        print(f"[source-limits] resolved {folder}", flush=True)
    described = os.path.join(directory, "plan.json")
    open(described, "w", encoding="utf-8").write(json.dumps(plan))
    sys.exit(subprocess.run(["repo", "./" + os.path.relpath(os.path.join(here, "source-limits.ts"), root), tree, described], cwd=root, env=environment, stdin=subprocess.DEVNULL).returncode)
