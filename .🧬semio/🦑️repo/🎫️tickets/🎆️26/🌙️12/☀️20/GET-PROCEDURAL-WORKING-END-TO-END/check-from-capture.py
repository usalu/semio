"""📸️ Checks and tests one frozen copy of the tree, the same one the component build can start from.

Usage (from anywhere):
  python3 check-from-capture.py capture [<workspace folder>...] [--despite=<part of a path>...]   refuses while a declared Rust module has no file (each --despite accepts one that is known to reach no check), else takes a snapshot, settles the locks of the component build and of the named folders, prints its path
  python3 check-from-capture.py compare <since HH:MM> lists the live sources changed since then that differ from the current capture
  python3 check-from-capture.py root                              prints the path of the current capture (for ONE_LOCAL_CARGO_ROOT)
  python3 check-from-capture.py run check|test <workspace folder> [<cargo arguments>...]   runs repo cargo inside the current capture, shared store
  python3 check-from-capture.py rebase [<root>] [--dry]           names the warm lanes' recorded sources for <root> (default: the live tree): needed before ANY cargo run on another root than the last one
  python3 check-from-capture.py build-from-capture                makes start-build.sh continue on exactly the current capture

Any number of jobs may use one capture. The capture stays until three newer unused snapshots exist, or disk space runs short.
"""
import fcntl, glob, json, os, re, subprocess, sys, time

here = os.path.dirname(os.path.abspath(__file__))
root = os.path.abspath(os.path.join(here, *[".."] * 7))
generated = os.path.join(here, "🗑️generated")
record = os.path.join(generated, "capture.json")
environment = {**os.environ, "SEMIO_LANGUAGE": "en", "SEMIO_OFFLOAD": "never", "SEMIO_REPO_SELF_REINSTALL": "off", "SEMIO_BUILD_MODE": "prototype"}
component_workspaces = ["🌎️hub", *sorted(os.path.relpath(os.path.dirname(path), root) for pattern in ("✏️s/🔌️plugins/🌊️flow/🧩️extensions/*/Cargo.toml", "✏️s/🔌️plugins/📖️playbook/🧩️extensions/*/Cargo.toml") for path in glob.glob(os.path.join(glob.escape(root), pattern)))]


def test_only(row):
    """🧪️ Whether the declaration of a missing module stands under `#[cfg(test)]`, which no check or build of ours compiles."""
    declaring, target = row.split(" -> ", 1)
    lines = open(os.path.join(root, declaring), encoding="utf-8").read().splitlines()
    places = [place for place, line in enumerate(lines) if f'"{target}"' in line]
    return bool(places) and all(any(line.strip() == "#[cfg(test)]" for line in lines[max(place - 2, 0):place]) for place in places)


def foreign_plugins():
    """🧭️ The plugin folders none of whose crates the component builds or the extension workspaces use (read from their lock files): a half-delivered batch there cannot reach a check or build of ours."""
    used, components = set(), ("semio-hub-procedural-component", "semio-hub-flow-component", "semio-hub-playbook-component")
    for workspace in component_workspaces:
        path, needs = os.path.join(root, workspace, "Cargo.lock"), {}
        if not os.path.exists(path):
            continue
        for block in open(path, encoding="utf-8").read().split("[[package]]")[1:]:
            listed = re.search(r"dependencies = \[(.*?)\]", block, re.S)
            needs.setdefault(re.search(r'name = "(.*?)"', block).group(1), set()).update(word.split()[0] for word in re.findall(r'"(.*?)"', listed.group(1) if listed else ""))
        open_names = list(components) if workspace == "🌎️hub" else list(needs)
        while open_names:
            name = open_names.pop()
            if name not in used:
                used.add(name)
                open_names += needs.get(name, ())
    plugins = os.path.join(root, "✏️s", "🔌️plugins")
    foreign = []
    for plugin in sorted(os.listdir(plugins)):
        manifests = glob.glob(os.path.join(glob.escape(os.path.join(plugins, plugin)), "**", "Cargo.toml"), recursive=True)
        names = {found.group(1) for path in manifests for found in [re.search(r'^name = "(.*?)"', open(path, encoding="utf-8").read(), re.M)] if found}
        if names and not names & used:
            foreign.append(f"✏️s/🔌️plugins/{plugin}/")
    return foreign


def keep():
    """🔒️ Holds every tree a pointer names (the newest capture, capture-root, snapshot-taken) under this process's pid until the pointer names another one; one keeper runs at a time."""
    os.makedirs(generated, exist_ok=True)
    lock = open(os.path.join(generated, "holder.lock"), "w")
    try:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError:
        return
    held, mine = set(), str(os.getpid())
    while True:
        wanted = set()
        for name in ("capture-root", "snapshot-taken", "capture.json"):
            try:
                text = open(os.path.join(generated, name), encoding="utf-8").read().strip()
                tree = json.loads(text)["root"] if name.endswith(".json") else text
            except (OSError, ValueError, KeyError):
                continue
            if os.path.isdir(tree):
                wanted.add(tree)
        for tree in wanted:
            directory = os.path.join(os.path.dirname(tree), ".holders", os.path.basename(tree))
            os.makedirs(directory, exist_ok=True)
            open(os.path.join(directory, mine), "w").close()
        for tree in held - wanted:
            try:
                os.remove(os.path.join(os.path.dirname(tree), ".holders", os.path.basename(tree), mine))
            except FileNotFoundError:
                pass
        held = wanted
        time.sleep(2)


def start_keeper():
    subprocess.Popen([sys.executable, "-I", os.path.abspath(__file__), "keep"], stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)


def mixed(copy, since):
    """🪞️ The sources that changed in the live tree since the capture started and differ from the copy, so a mixed copy is never built from unknowingly."""
    found = []
    for top in ("🧰️framework", "✏️s", "🌎️hub"):
        for directory, names, files in os.walk(os.path.join(root, top)):
            names[:] = [name for name in names if name not in ("node_modules", ".git", ".cache", "target", "🗑️generated")]
            for name in files:
                live = os.path.join(directory, name)
                try:
                    status = os.stat(live)
                    if max(status.st_mtime, status.st_ctime) < since:
                        continue
                    relative = os.path.relpath(live, root)
                    held = os.path.join(copy, relative)
                    if not os.path.exists(held) or open(held, "rb").read() != open(live, "rb").read():
                        found.append(relative)
                except OSError:
                    continue
    return sorted(found)


def rebase(target, *flags):
    script = os.path.relpath(os.path.join(here, "rebase-lanes.ts"), root)
    done = subprocess.run(["repo", "./" + script, target, *flags], cwd=root, env=environment, stdin=subprocess.DEVNULL)
    if done.returncode:
        sys.exit(done.returncode)


def current():
    if not os.path.exists(record):
        sys.exit("no capture yet: python3 check-from-capture.py capture")
    path = json.load(open(record, encoding="utf-8"))["root"]
    if not os.path.isdir(path):
        sys.exit(f"the capture {path} is gone: take a new one")
    return path


verb, arguments = (sys.argv[1], sys.argv[2:]) if len(sys.argv) > 1 else ("", [])
if verb == "capture":
    accepted = [word.split("=", 1)[1] for word in arguments if word.startswith("--despite=")]
    arguments = [word for word in arguments if not word.startswith("--despite=")]
    standing = os.path.join(generated, "despite")
    if os.path.exists(standing):
        accepted += [line.strip() for line in open(standing, encoding="utf-8") if line.strip()]
    unused = foreign_plugins()
    accepted += unused
    print("[unused plugins] " + ", ".join(unused), file=sys.stderr)
    listed = subprocess.run([sys.executable, "-I", os.path.join(here, "source-completeness.py"), root, "24"], capture_output=True, text=True, encoding="utf-8")
    missing = [line for line in listed.stdout.splitlines() if ".rs -> " in line and not any(part in line for part in accepted) and not test_only(line)]
    if listed.returncode not in (0, 1) or missing:
        sys.exit("no capture: declared Rust modules without a file\n" + "\n".join(missing or [listed.stderr]))
    manifests = [f"{folder}/Cargo.toml" for folder in dict.fromkeys([*component_workspaces, *(folder.rstrip("/") for folder in arguments)])]
    manifests = ["Cargo.toml", "✏️s/Cargo.toml", *manifests]
    script = os.path.relpath(os.path.join(here, "capture-scoped.ts"), root)
    complete = subprocess.run([sys.executable, "-I", os.path.join(here, "manifest-completeness.py"), root], capture_output=True, text=True, encoding="utf-8")
    if complete.returncode:
        sys.exit("no capture: a manifest batch is half arrived\n" + complete.stdout + complete.stderr)
    gate = lambda tree: subprocess.run([sys.executable, "-I", os.path.join(here, "lock-gate.py"), tree], stdout=sys.stderr).returncode
    if gate(root):
        sys.exit("no capture: a lock of the live tree does not resolve, see [lock-gate] above")
    started = time.time()
    for attempt in (1, 2):
        granted = [] if os.environ.get("SEMIO_HOST_CAPACITY_GRANT") else ["repo", "capacity", "run", "--memory=512", "--"]
        done = subprocess.run([*granted, "repo", "./" + script, *manifests], cwd=root, env=environment, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, text=True)
        if done.returncode != 241 or attempt == 2:
            break
        print("the capture ended with exit 241: trying once more", file=sys.stderr, flush=True)
    lines = [line for line in done.stdout.splitlines() if line.startswith('{"root"')]
    if done.returncode or not lines:
        sys.exit(done.returncode or 1)
    os.makedirs(generated, exist_ok=True)
    open(record, "w", encoding="utf-8").write(lines[-1] + "\n")
    start_keeper()
    differing = mixed(json.loads(lines[-1])["root"], started - 5)
    print(f"[mixed-copy] {len(differing)} file(s) changed since the capture started differ from the copy" + "".join("\n[mixed-copy]   " + path for path in differing), file=sys.stderr)
    complete = subprocess.run([sys.executable, "-I", os.path.join(here, "manifest-completeness.py"), json.loads(lines[-1])["root"]], capture_output=True, text=True, encoding="utf-8")
    print(complete.stdout.rstrip(), file=sys.stderr)
    if complete.returncode or gate(json.loads(lines[-1])["root"]):
        sys.exit("the capture is not usable: see the manifest check or [lock-gate] above")
    print(json.loads(lines[-1])["root"])
elif verb == "compare" and arguments:
    since = time.mktime(time.strptime(time.strftime("%Y-%m-%d ") + arguments[0], "%Y-%m-%d %H:%M"))
    print("\n".join(mixed(current(), since)) or "no difference")
elif verb == "keep":
    keep()
elif verb == "root":
    print(current())
elif verb == "run" and len(arguments) >= 2 and arguments[0] in ("check", "test"):
    action, folder, *more = arguments
    manifest = os.path.join(current(), folder, "Cargo.toml")
    if not os.path.exists(manifest):
        sys.exit(f"no {manifest}: name a workspace folder that the capture holds")
    keep = "--keep-going" if action == "check" else "--no-fail-fast"
    rebase(current())
    sys.exit(subprocess.run(["repo", "cargo", "--store=shared", "--configuration=prototype", "--", action, keep, "--locked", "--manifest-path", manifest, *more], cwd=root, env=environment, stdin=subprocess.DEVNULL).returncode)
elif verb == "rebase":
    flags = [word for word in arguments if word == "--dry"]
    rebase(next((os.path.abspath(word) for word in arguments if word != "--dry"), root), *flags)
elif verb == "build-from-capture":
    path = current()
    if not os.path.exists(os.path.join(path, "🌎️hub", "Cargo.lock")):
        sys.exit("the capture has no hub lock: capture again")
    open(os.path.join(generated, "snapshot-taken"), "w", encoding="utf-8").write(path + "\n")
    print(f"start-build.sh will continue on {path}")
else:
    sys.exit(__doc__)
