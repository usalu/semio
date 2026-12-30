"""🔀️ The norm import/export from live into the frozen tree as one step, the IO rework kept out; live is never written.

`sh exchange-install.sh --check | --go | --back`. --check writes nothing into the frozen tree and proves the locks on a scratch copy; --go (after a green --check, while no run can start) writes the frozen files, switches the shield and fits the locks; --back restores every file byte for byte.
EXCHANGE_REHEARSAL=<folder> runs all three on copies in that folder (norm-frozen, foreign-overlay, foreign-theirs, the shield and the sync list) and leaves the real ones alone.
What goes in is computed from live at the moment of the call, so later work of the norm sessions is kept: norm-exchange-frozen-files.txt names the files, `taken` removes the IO member and the uses of calamine and lopdf.
"""
import glob, hashlib, json, os, re, shutil, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.getcwd()
FROZEN = os.path.expanduser("~/norm-frozen")
NORM = "✏️s/🔌️plugins/📕️norm"
CONTRACT = NORM + "/📇️registry/🧬️contract"
STORE = os.path.expanduser("~/build-pause/exchange-install")
INSTALLED, GREEN = os.path.join(STORE, "installed.json"), os.path.join(STORE, "green.json")
KEPT, THEIRS = os.path.expanduser("~/build-pause/foreign-overlay"), os.path.expanduser("~/build-pause/foreign-theirs")
LIST, BASE = os.path.join(HERE, "norm-exchange-frozen-files.txt"), os.path.join(HERE, "exchange-install.base.json")
SHIELD, ONLY = os.path.join(HERE, "norm-foreign-overlay.py"), os.path.join(HERE, "norm-shared-sync.only")
if REHEARSAL := os.environ.get("EXCHANGE_REHEARSAL"):
    FROZEN, STORE, KEPT, THEIRS = (os.path.join(REHEARSAL, n) for n in ("norm-frozen", "store", "foreign-overlay", "foreign-theirs"))
    INSTALLED, GREEN = os.path.join(STORE, "installed.json"), os.path.join(STORE, "green.json")
    BASE, SHIELD, ONLY = (os.path.join(REHEARSAL, os.path.basename(n)) for n in (BASE, SHIELD, ONLY))
EXCHANGE_MARKS = ["|INPUT_SCHEMA", "|norm_exchange", "|norm-exchange", "|_IMPORT_STDIO_KINDS"]
IO_MARK = re.compile(r"io_entries|IoEntry|io_mechanism|plugin_norm_io|plugin-norm-io|HubEdges|MeshHub|decode_native_snapshot|🚪️io/📦️packages/🦀️rust\",|World3dMarker \{[^{}]*\bcolor:")
JOURNALS, HERE_MACHINE = "/Volumes/semio-store/v1/origins/*/segments/*.jsonl", "g1-m08"


def refuse(reason):
    """🛑️ Ends with the reason."""
    sys.exit(f"REFUSED: {reason}")


def data(path):
    """📄️ The bytes of a file, or None when there is none."""
    return open(path, "rb").read() if os.path.isfile(path) else None


def digest(content):
    return None if content is None else hashlib.sha256(content).hexdigest()


def cut(text, pattern, name, count=1):
    """✂️ Removes exactly `count` matches; anything else means the file changed in a way that needs a look."""
    found = len(re.findall(pattern, text, re.M | re.S))
    if found != count:
        refuse(f"{name}: expected {count} of {pattern!r}, found {found}")
    return re.sub(pattern, "", text, flags=re.M | re.S)


def taken(name):
    """🧺️ The frozen content of a file: live's, without the IO member and without the two readers that are not downloaded."""
    content = data(name)
    if content is None:
        refuse(f"not in live: {name}")
    text = content.decode()
    if name == NORM + "/Cargo.toml":
        text = cut(text, r'^ *"🚪️io/📦️packages/🦀️rust",\n', name)
    elif name == CONTRACT + "/🔀️exchange/📦️packages/🦀️rust/Cargo.toml":
        text = cut(text, r"^(calamine|lopdf) = [^\n]*\n", name, 2)
    elif name == CONTRACT + "/🖥️app-surface/🎛️live-editor/📦️packages/🦀️rust/Cargo.toml":
        text = cut(cut(text, r"^(calamine|lopdf) = [^\n]*\n", name, 2), r' "dep:(calamine|lopdf)",', name, 2)
    elif name == CONTRACT + "/🔀️exchange/🧪️tests/🔬️unit/🦀️.rs":
        text = cut(text, r"^#\[test\]\nfn (xlsx_is_read_by_calamine|pdf_is_read_by_lopdf)\(\) \{\n.*?^\}\n\n?", name, 2)
    elif name == CONTRACT + "/🖥️app-surface/📤️exchange-commands/🧪️tests/🤝️acceptance/🦀️.rs":
        text, arm = re.subn(r"^        InputFormat::Xlsx => \{\n.*?^        \}\n", "        InputFormat::Xlsx => {}\n", text, flags=re.M | re.S)
        text = cut(text, r'^    if extension == "pdf" \{\n.*?^    \}\n', name)
        head = "fn third_party_report_text(extension: &str, bytes: &[u8]) -> String {"
        call = "                let text = third_party_report_text(format, &bytes);\n"
        if arm != 1 or text.count(head) != 1 or text.count(call) != 1:
            refuse(f"{name}: the acceptance test changed; adapt exchange-install.py")
        text = text.replace(head, "fn third_party_report_text(bytes: &[u8]) -> String {").replace(call, '                if format == "pdf" {\n                    continue;\n                }\n                let text = third_party_report_text(&bytes);\n')
    if re.search(r"calamine::|lopdf::|^(calamine|lopdf) =|dep:(calamine|lopdf)", text, re.M):
        refuse(f"{name}: a use of calamine or lopdf is left")
    if IO_MARK.search(text):
        refuse(f"{name}: carries the IO rework")
    return text.encode()


def files():
    """📋️ The files of the take-in."""
    return [line for line in open(LIST, encoding="utf-8").read().splitlines() if line and not line.startswith("HELD ")]


def per_norm(name):
    return name.startswith(NORM + "/🗿️artifacts/")


def shield_text():
    """🛡️ norm-foreign-overlay.py without the marks of the import/export; the IO rework stays marked."""
    text = open(SHIELD, encoding="utf-8").read()
    for mark in EXCHANGE_MARKS:
        if text.count(mark) == 1:
            text = text.replace(mark, "")
        elif mark in text:
            refuse(f"norm-foreign-overlay.py names {mark} more than once")
    return text.encode()


def released():
    """🔓️ The set aside copies the shield must forget: per-norm files of the take-in (editors and snapshot modules)."""
    return [os.path.join(store, name) for name in files() if per_norm(name) for store in (KEPT, THEIRS) if os.path.isfile(os.path.join(store, name))]


def legitimate(name):
    """🧷️ What a norm sync writes for a shielded file right now, or None."""
    kept, theirs = os.path.join(KEPT, name), os.path.join(THEIRS, name)
    if not os.path.isfile(kept):
        return None
    if os.path.isfile(theirs):
        merged = subprocess.run(["git", "merge-file", "-p", os.path.abspath(name), theirs, kept], capture_output=True)
        if merged.returncode == 0:
            return merged.stdout
    return data(kept)


def base():
    """📌️ The frozen state the take-in was prepared against; written once."""
    if not os.path.isfile(BASE):
        json.dump({name: digest(data(os.path.join(FROZEN, name))) for name in files()}, open(BASE, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
        print(f"base       written: {os.path.basename(BASE)}")
    return json.load(open(BASE, encoding="utf-8"))


def foreign_writes(since):
    """👥️ The files of the take-in another machine wrote after `since` (epoch milliseconds), with that machine."""
    wanted, found = set(files()), {}
    for journal in glob.glob(JOURNALS):
        if os.path.getmtime(journal) * 1000 < since or HERE_MACHINE in journal:
            continue
        for line in open(journal, encoding="utf-8", errors="replace"):
            try:
                row = json.loads(line)
                at, origin = int(row["hlc"].split("-")[0]), row["hlc"].split("-", 2)[2]
            except (ValueError, KeyError, IndexError):
                continue
            if at > since and origin != HERE_MACHINE and row.get("path") in wanted:
                found[row["path"]] = origin
    return found


def judged():
    """⚖️ The new contents, after refusing every frozen file that is neither as prepared against, nor as a norm sync leaves it, nor already new."""
    before, after, odd = base(), {}, []
    for name in files():
        if name not in before:
            refuse(f"not in the base: {name}")
        after[name] = taken(name)
        now = digest(data(os.path.join(FROZEN, name)))
        if now not in (before[name], digest(after[name]), digest(legitimate(name)), digest(data(name))):
            odd.append(name)
    if odd:
        refuse("the frozen tree differs from the state this was prepared against:\n  " + "\n  ".join(odd))
    return after


def mounted(after):
    """🧩️ Every file the new sources mount or include is there."""
    missing = []
    for name, content in after.items():
        if not name.endswith(".rs"):
            continue
        for path in re.findall(r'(?m)^[^/\n]*(?:include(?:_str|_bytes)?!\(\s*|#\[path\s*=\s*)"([^".][^"]*|\.\.[^"]*)"', content.decode()):
            target = os.path.normpath(os.path.join(os.path.dirname(name), path))
            already = f'"{path}"'.encode() in (data(os.path.join(FROZEN, name)) or b"")
            if target not in after and not already and not os.path.exists(os.path.join(FROZEN, target)):
                missing.append(f"{name} -> {path}")
    if missing:
        refuse("mounted but absent:\n  " + "\n  ".join(missing))


def workspaces():
    """🗂️ The manifests whose locks must fit: the norm plugin and its artifact workspaces."""
    artifacts = os.path.join(FROZEN, NORM, "🗿️artifacts")
    return [NORM + "/Cargo.toml"] + sorted(f"{NORM}/🗿️artifacts/{d}/Cargo.toml" for d in os.listdir(artifacts) if os.path.isfile(os.path.join(artifacts, d, "Cargo.toml")))


def resolve(tree, extra):
    """🔒️ `update --workspace --offline` for every workspace in `tree`; the failures."""
    subprocess.run(["sh", os.path.join(HERE, "ensure-store-mounted.sh")], check=True)
    failed = []
    for manifest in workspaces():
        ran = subprocess.run(["repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1", "--language=en", "--", "update", "--workspace", "--offline", *extra, "--manifest-path", os.path.join(tree, manifest)], capture_output=True, text=True, timeout=900)
        print(f"{'ok' if ran.returncode == 0 else 'RED':10} lock {manifest[len(NORM) + 1:]}")
        if ran.returncode:
            failed.append(f"{manifest}:\n{(ran.stdout + ran.stderr)[-1500:]}")
    return failed


def stubbed(where, after):
    """🧬️ The manifests and locks of the frozen tree with the new files, and an empty file for every declared target: what resolving reads."""
    def put(name, content):
        target = os.path.join(where, name)
        os.makedirs(os.path.dirname(target), exist_ok=True)
        open(target, "wb").write(content)
    manifests = []
    for directory, folders, names in os.walk(FROZEN):
        folders[:] = [f for f in folders if f not in ("node_modules", ".venv", "target", ".cache")]
        for name in names:
            relative = os.path.relpath(os.path.join(directory, name), FROZEN)
            if name in ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml") or relative.startswith(".cargo/"):
                put(relative, data(os.path.join(directory, name)))
                if name == "Cargo.toml":
                    manifests.append(relative)
    for name, content in after.items():
        if name.endswith("Cargo.toml"):
            put(name, content)
            manifests.append(name)
    for manifest in set(manifests):
        folder = os.path.dirname(manifest)
        declared = re.findall(r'(?m)^path\s*=\s*"([^"]+\.rs)"', open(os.path.join(where, manifest), encoding="utf-8").read())
        for path in declared + ["src/lib.rs", "src/main.rs", "build.rs"]:
            target = os.path.normpath(os.path.join(folder, path))
            if target.startswith(".."):
                continue
            if path in declared or os.path.isfile(os.path.join(FROZEN, target)):
                put(target, b"")


def check():
    """🚦️ Judges files, mounts, shield and locks; records the green state."""
    started = int(time.time() * 1000)
    after = judged()
    mounted(after)
    shield_text()
    os.makedirs(STORE, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="scratch-", dir=STORE) as work:
        stubbed(work, after)
        failed = resolve(work, [])
    if failed:
        if os.path.exists(GREEN):
            os.remove(GREEN)
        refuse("the locks do not resolve offline:\n" + "\n".join(failed))
    changed = [name for name in after if digest(after[name]) != digest(data(os.path.join(FROZEN, name)))]
    json.dump({"at": started, "files": {name: digest(content) for name, content in after.items()}}, open(GREEN, "w"), ensure_ascii=False)
    print(f"files      {len(after)}, of these {len(changed)} change the frozen tree, {sum(not os.path.exists(os.path.join(FROZEN, n)) for n in changed)} of them new")
    print(f"filtered   {', '.join(n[len(NORM) + 1:] for n in after if after[n] != data(n))}")
    print(f"shield     {len(EXCHANGE_MARKS)} marks and {len(released())} set aside copies are released")
    print("GREEN")


def starting():
    """⏳️ Why a run could read the frozen tree now, or None."""
    if REHEARSAL:
        return None
    listed = subprocess.run(["ps", "axo", "command="], capture_output=True, text=True).stdout.splitlines()
    busy = next((line for line in listed if re.search(r"norm-(shared-sync|frozen-sync|typecheck)\.py|norm-frozen-build\.sh |norm-shared-tests\.sh|norm-wasm-check\.sh", line) or (FROZEN + "/") in line), None)
    if busy:
        return f"a run uses the frozen tree: {busy[:160]}"
    for queue in [m.group(1) for line in listed if (m := re.search(r"norm-queue\.sh (\S+)", line))]:
        limit = (queue if os.path.isabs(queue) else os.path.join(HERE, queue)) + ".limit"
        if (open(limit).read().strip() if os.path.isfile(limit) else "2") != "0":
            return f"the queue can start a run; write 0 into {os.path.basename(limit)} first"
    return None


def write(path, content):
    """✍️ Puts a file in place with the time of now, so cargo rebuilds it; None removes it and the folders it leaves empty."""
    if content is None:
        os.remove(path)
        folder = os.path.dirname(path)
        while folder.startswith(FROZEN + "/") and not os.listdir(folder):
            os.rmdir(folder)
            folder = os.path.dirname(folder)
        return
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path + ".installing", "wb").write(content)
    os.replace(path + ".installing", path)


def restore(record):
    """↩️ Puts every recorded file back to its bytes from before."""
    for index, entry in enumerate(record["files"]):
        old = data(os.path.join(record["stamp"], str(index))) if entry["old"] else None
        if digest(data(entry["path"])) != entry["old"]:
            write(entry["path"], old)


def go():
    """🚀️ Backs up everything it may write, then writes the files, the shield, the sync list and the locks."""
    if not os.path.isfile(GREEN):
        refuse("no green --check")
    if os.path.isfile(INSTALLED):
        refuse(f"already installed ({INSTALLED}); --back first")
    if reason := starting():
        refuse(reason)
    after = judged()
    mounted(after)
    record = json.load(open(GREEN))
    if written := foreign_writes(record["at"]):
        refuse("another machine wrote files of the take-in since --check; look at them, then --check again:\n  " + "\n  ".join(f"{origin} {name}" for name, origin in written.items()))
    green = record["files"]
    for name in after:
        if green.get(name) != digest(after[name]):
            print(f"note       changed in live since --check, the newer version goes in: {name[len(NORM) + 1:]}")
    new = {os.path.join(FROZEN, name): content for name, content in after.items()}
    new[SHIELD] = shield_text()
    listed = open(ONLY, encoding="utf-8").read().splitlines() if os.path.isfile(ONLY) else None
    if listed is not None:
        add = [name[len(NORM) + 1:] for name in after if name.startswith(NORM + "/") and not per_norm(name) and after[name] == data(name)]
        new[ONLY] = "".join(line + "\n" for line in listed + [a for a in add if a not in listed]).encode()
    for path in released():
        new[path] = None
    locks = [os.path.join(FROZEN, m[: -len("toml")] + "lock") for m in workspaces()]
    stamp = os.path.join(STORE, time.strftime("%Y%m%d%H%M%S"))
    os.makedirs(stamp)
    record = {"stamp": stamp, "files": []}
    for path in [p for p, content in new.items() if digest(content) != digest(data(p))] + locks:
        old = data(path)
        if old is not None:
            shutil.copy2(path, os.path.join(stamp, str(len(record["files"]))))
        record["files"].append({"path": path, "old": digest(old), "new": digest(new[path]) if path in new else None, "lock": path in locks})
    json.dump(record, open(INSTALLED, "w"), ensure_ascii=False, indent=1)
    try:
        for entry in record["files"]:
            if not entry["lock"]:
                write(entry["path"], new[entry["path"]])
        if failed := resolve(FROZEN, []):
            raise RuntimeError("\n".join(failed))
    except BaseException as error:
        restore(record)
        os.remove(INSTALLED)
        refuse(f"rolled back: {error}")
    for entry in record["files"]:
        if entry["lock"]:
            entry["new"] = digest(data(entry["path"]))
    json.dump(record, open(INSTALLED, "w"), ensure_ascii=False, indent=1)
    print(f"INSTALLED {len(record['files'])} files; the files from before are in {stamp}")
    print("first proof, before any large run: repo cargo … check -p semio-s-plugin-norm-app-surface-live-editor on the frozen norm workspace")


def back():
    """↩️ Restores what --go wrote; refuses when a file other than a lock was written since."""
    if not os.path.isfile(INSTALLED):
        refuse("nothing is installed")
    record = json.load(open(INSTALLED))
    if reason := starting():
        refuse(reason)
    if edited := [e["path"] for e in record["files"] if not e["lock"] and digest(data(e["path"])) not in (e["old"], e["new"])]:
        refuse("written since --go, take these back by hand:\n  " + "\n  ".join(edited))
    restore(record)
    os.remove(INSTALLED)
    print(f"RESTORED {len(record['files'])} files")


actions = {"--check": check, "--go": go, "--back": back}
if len(sys.argv) != 2 or sys.argv[1] not in actions:
    sys.exit(__doc__)
actions[sys.argv[1]]()
