"""🔎️ Type check of one norm without cargo: the norm's files of live (foreign lines out, as in a run) and shared sources of the frozen tree go into a scratch folder, rustc reads the libraries of the build folder and writes only into the scratch folder.
usage (through norm-typecheck.sh): norm-typecheck.py <scratch folder> <norm> [crate …]
exit code: 0 no errors, 1 errors, 3 something could not be checked."""
import collections, ctypes, glob, importlib.util, json, os, re, subprocess, sys, time, tomllib

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("frozen_sync", HERE + "/norm-frozen-sync.py")
sync = importlib.util.module_from_spec(spec); spec.loader.exec_module(sync)
LIVE, FROZEN, ARTIFACTS = sync.LIVE, sync.FROZEN, sync.ARTIFACTS
PAUSE = os.path.expanduser("~/build-pause/")
SCRATCH, NORM, *ASKED = sys.argv[1:]
SCRATCH = os.path.realpath(SCRATCH)
TREE, OUT = SCRATCH + "/tree", SCRATCH + "/out"
PREFIX = "semio-s-artifact-norm-" + NORM
CHANNEL = tomllib.load(open(FROZEN + "/rust-toolchain.toml", "rb"))["toolchain"]["channel"]
def pause_for_a_starting_run():
    """🚪️ A starting norm run needs the build folder for itself (it may have to grow): no rustc while its mark is younger than 8 minutes."""
    while True:
        try:
            if time.time() - os.path.getmtime(HERE + "/🗑️generated/run-starting") > 480: return
        except FileNotFoundError: return
        time.sleep(3)


RUSTC = glob.glob(os.path.expanduser(f"~/.rustup/toolchains/{CHANNEL}*/bin/rustc"))[0]


def dated(path):
    """🕰️ The time of a file, 0 when a run that uses the build folder has just removed it."""
    try: return os.path.getmtime(path)
    except OSError: return 0


clonefile = ctypes.CDLL(None, use_errno=True).clonefile
read = lambda path: open(path, "rb").read()


def write(name, content):
    target = os.path.join(TREE, name)
    os.makedirs(os.path.dirname(target), exist_ok=True)
    with open(target, "wb") as new: new.write(content)


def frozen(name):
    """🧊️ Clones a shared file of the frozen tree into the scratch tree; False when it is there already or does not exist."""
    source, target = os.path.join(FROZEN, name), os.path.join(TREE, name)
    if name.startswith("..") or os.path.lexists(target) or not os.path.isfile(source): return False
    os.makedirs(os.path.dirname(target), exist_ok=True)
    return clonefile(source.encode(), target.encode(), 0) == 0


def gather():
    """📥️ The norm's files of live; a foreign file is our set aside copy with our later edits, or stays out."""
    folders = [name for name in os.listdir(os.path.join(LIVE, ARTIFACTS)) if name.endswith(NORM)]
    if len(folders) != 1: sys.exit("unknown norm " + NORM)
    base = ARTIFACTS + "/" + folders[0]
    foreign = subprocess.run([sys.executable, "-I", "-B", HERE + "/norm-foreign-overlay.py", "list", NORM], capture_output=True, text=True, check=True).stdout
    foreign = {ARTIFACTS + "/" + re.sub(r"^foreign (set aside copy|frozen copy|new file) ", "", line) for line in foreign.splitlines()}
    for name in sync.listed(base):
        if not os.path.isfile(os.path.join(LIVE, name)): continue
        if name not in foreign: write(name, sync.fitted(name)); continue
        kept, theirs = PAUSE + "foreign-overlay/" + name, PAUSE + "foreign-theirs/" + name
        if not os.path.exists(kept): kept = os.path.join(FROZEN, name)
        if not os.path.exists(kept): continue
        content = read(kept)
        if os.path.exists(theirs):
            merged = subprocess.run(["git", "merge-file", "-p", os.path.join(LIVE, name), theirs, kept], capture_output=True)
            if merged.returncode == 0: content = merged.stdout
            else: print("NOTE our set aside copy without later edits is checked:", shown(os.path.join(TREE, name)))
        write(name, content)
    return base


def follow(names):
    """🔗️ Brings the shared files that the sources include by a relative path."""
    waiting = list(names)
    while waiting:
        name = waiting.pop()
        if not name.endswith(".rs"): continue
        text = read(os.path.join(TREE, name)).decode(errors="replace")
        for path in re.findall(r'(?:include(?:_str|_bytes)?!\(\s*|#\[path\s*=\s*)"([^"]+)"', text):
            target = os.path.normpath(os.path.join(os.path.dirname(name), path))
            if frozen(target): waiting.append(target)


def shown(path):
    """🏷️ A place as `<norm folder>/…`, or as a shared file of the frozen tree."""
    path = os.path.normpath(path)
    name = os.path.relpath(path, FROZEN if path.startswith(FROZEN + "/") else TREE)
    return name.split("/", 4)[-1] if name.startswith(ARTIFACTS) else "shared (frozen): " + name


class Libraries:
    """📚️ The libraries of the build folder that belong together: each is chosen by the exact hash its users were built with."""

    def __init__(self):
        folders = [folder for name in ("norm-native*", "norm-proof", "norm-proof/b") for folder in glob.glob(os.path.expanduser(f"~/{name}/build/debug/build"))]
        self.files, self.packages, self.info, self.chosen, self.names = {}, {}, {}, {}, {}
        newest = lambda folder: max((dated(path) for path in glob.glob(folder + "/semio-s-artifact-norm-*")), default=0)
        self.folder = max(folders, key=newest, default="")
        for path in glob.glob(self.folder + "/*/*/out/lib*"):
            if not path.endswith((".rmeta", ".dylib")): continue
            self.files.setdefault(os.path.basename(path)[3:].rsplit(".", 1)[0], []).append(path)
            self.packages.setdefault(path.split("/")[-4], []).append(path)
        self.sysroot = {os.path.basename(path)[3:].rsplit(".", 1)[0] for path in glob.glob(os.path.dirname(os.path.dirname(RUSTC)) + "/lib/rustlib/*/lib/lib*")}
        others = [max(paths, key=dated) for package, paths in self.packages.items() if package.startswith("semio-s-artifact-norm-") and not package.startswith(PREFIX)]
        tested = [path for path in self.packages.get("semio-s-plugin-norm-compliance", []) if path.endswith(".rmeta") and self.has_feature(path, "compliance-testing")]
        for path in sorted(tested, key=dated, reverse=True):
            if self.accept(path): break
        for path in sorted(others, key=dated, reverse=True)[:60]: self.accept(path)

    def has_feature(self, path, feature):
        """🎚️ Whether cargo built a library with a feature, from the record beside it."""
        records = glob.glob(os.path.dirname(os.path.dirname(path)) + "/fingerprint/lib-*.json")
        return any(feature in json.loads(open(record, encoding="utf8").read())["features"] for record in records)

    def described(self, path):
        if path not in self.info:
            text = subprocess.run([RUSTC, "-Z", "ls=root", path], capture_output=True, text=True).stdout
            own = re.search(r"^hash (\w+)", text, re.M)
            self.info[path] = (own and own[1], re.findall(r"^\d+ (\S+) hash (\w+) ", text, re.M))
        return self.info[path]

    def accept(self, path):
        """🧩️ Takes a library with everything it was built with; False when a part is gone or differs from what is chosen already."""
        found, waiting = {}, [(os.path.basename(path)[3:].rsplit(".", 1)[0], self.described(path)[0], path)]
        while waiting:
            key, svh, file = waiting.pop()
            known = self.chosen.get(key) or found.get(key)
            if known:
                if known[0] != svh: return False
                continue
            if file is None:
                if key in self.sysroot: continue
                file = next((f for f in self.files.get(key, []) if f.endswith(".dylib") or self.described(f)[0] == svh), None)
                if file is None: return False
            name = key.rsplit("-", 1)[0]
            if name.startswith("semio") and any(other != key for other in [self.names.get(name, key)] + [k for k in found if k.rsplit("-", 1)[0] == name]): return False
            found[key] = (svh, file)
            waiting += [(k, h, None) for k, h in self.described(file)[1]]
        self.chosen.update(found)
        self.names.update((key.rsplit("-", 1)[0], key) for key in found)
        return True

    def library(self, package):
        """📖️ The chosen file of a package, `None` when the build folder has none that fits."""
        paths = sorted(self.packages.get(package, []), key=dated, reverse=True)
        return next((file for _, file in self.chosen.values() if file.split("/")[-4] == package), None) or next((p for p in paths if os.path.exists(p) and self.accept(p)), None)

    def folders(self):
        return sorted({os.path.dirname(file) for _, file in self.chosen.values()})


class Crate:
    def __init__(self, folder, manifest, workspace, home):
        self.folder, self.manifest, self.package, self.home = folder, manifest, manifest["package"]["name"], home
        self.edition = manifest["package"].get("edition", "2021")
        if not isinstance(self.edition, str): self.edition = workspace["package"]["edition"]
        lib = manifest.get("lib", {})
        self.name = lib.get("name", self.package.replace("-", "_"))
        self.root = os.path.normpath(os.path.join(folder, lib.get("path", "src/lib.rs")))
        self.tests = [(t["name"], os.path.normpath(os.path.join(folder, t.get("path", f"tests/{t['name']}.rs")))) for t in manifest.get("test", [])]
        self.uses = {kind: {key: self.dependency(key, value, workspace) for key, value in manifest.get(table, {}).items()} for kind, table in (("lib", "dependencies"), ("test", "dev-dependencies"))}
        self.features, self.optional = set(), set()

    def dependency(self, key, value, workspace):
        value = {} if isinstance(value, str) else value
        shared = workspace.get("dependencies", {}).get(key, {}) if value.get("workspace") else {}
        shared = {} if isinstance(shared, str) else shared
        return {"package": value.get("package") or shared.get("package") or key, "renamed": bool(value.get("package") or shared.get("package")), "features": set(value.get("features", [])) | set(shared.get("features", [])), "default": value.get("default-features", shared.get("default-features", True)), "optional": value.get("optional", False), "path": os.path.normpath(os.path.join(self.folder, value["path"]) if "path" in value else os.path.join(self.home, shared["path"])) if "path" in value or "path" in shared else None}

    def switch(self, features, crates):
        """🎚️ Switches features on with everything they switch on; tells whether anything changed."""
        waiting, changed, table = [f for f in features if f not in self.features], False, self.manifest.get("features", {})
        while waiting:
            feature = waiting.pop()
            if feature.startswith("dep:"): changed |= feature[4:] not in self.optional; self.optional.add(feature[4:]); continue
            if "/" in feature:
                key, wanted = feature.split("/", 1)
                if not key.endswith("?"): self.optional.add(key)
                use = self.uses["lib"].get(key.rstrip("?")) or self.uses["test"].get(key.rstrip("?"))
                if use and use["package"] in crates: changed |= crates[use["package"]].switch([wanted], crates)
                continue
            if feature in self.features: continue
            self.features.add(feature); changed = True
            if feature not in table: self.optional.add(feature)
            waiting += table.get(feature, [])
        return changed

    def externs(self, kind):
        uses = {**self.uses["lib"], **(self.uses["test"] if kind != "lib" else {})}
        return {key: use for key, use in uses.items() if not use["optional"] or key in self.optional}


def crates_of(base):
    workspace = tomllib.loads(read(os.path.join(TREE, base, "Cargo.toml")).decode())["workspace"]
    crates = {}
    for directory, _, files in os.walk(os.path.join(TREE, base)):
        if "Cargo.toml" in files:
            manifest = tomllib.loads(read(directory + "/Cargo.toml").decode())
            if "package" in manifest: crate = Crate(directory, manifest, workspace, os.path.join(TREE, base)); crates[crate.package] = crate
    changed = True
    while changed:
        changed = False
        for crate in crates.values():
            for use in [*crate.uses["lib"].values(), *crate.uses["test"].values()]:
                if use["package"] in crates and (crates[use["package"]].features or True):
                    changed |= crates[use["package"]].switch(use["features"] | ({"default"} if use["default"] and "default" in crates[use["package"]].manifest.get("features", {}) else set()), crates)
    return crates


class Checker:
    def __init__(self, crates, libraries):
        self.crates, self.libraries, self.state, self.errors, self.unchecked, self.targets, self.peak = crates, libraries, {}, set(), {}, 0, (0, "")
        self.causes = {}

    def skip(self, crate, kind, reason):
        """⏭️ Notes a target that could not be checked, under the crate or library that is the cause."""
        name = crate.package[len(PREFIX) + 1:] or "root"
        self.causes[crate.package] = reason
        self.unchecked.setdefault(reason, []).append(name if kind == "lib" else name + " (tests)")
        return False

    def library(self, package):
        """🏗️ The metadata of a crate of the norm, checked once with what it needs."""
        if package not in self.state:
            self.state[package] = None
            crate = self.crates[package]
            self.causes[package] = package + " has errors"
            self.state[package] = f"{OUT}/lib{crate.name}.rmeta" if self.compile(crate, "lib", crate.name, crate.root) else None
        return self.state[package]

    def undeclared(self, crate, kind, line):
        """🧾️ The manifest that has to declare the crate an error does not find; empty for a name that is no crate of the norm or the build folder."""
        unknown = re.search(r"(?:unlinked crate|unresolved import|can't find crate for) `(\w+)`", line)
        package = unknown and next((name for name in [*self.crates, *self.libraries.packages] if name.replace("-", "_") == unknown[1]), None)
        if not package: return ""
        table = "[dependencies]" if kind == "lib" else "[dependencies] or [dev-dependencies]"
        return f" -> {package} is not declared under {table} of {shown(crate.folder + '/Cargo.toml')}"

    def rebuilt(self, use):
        """🧱️ A shared crate that the build folder no longer holds, checked from the frozen sources; `None` for a macro crate or one outside the repository."""
        if not use["path"]: return None
        folder = use["path"].replace(TREE + "/", FROZEN + "/", 1)
        if not os.path.isfile(folder + "/Cargo.toml"): return None
        manifest, home = tomllib.loads(read(folder + "/Cargo.toml").decode()), folder
        if manifest.get("lib", {}).get("proc-macro"): return None
        while home != "/" and "workspace" not in (table := tomllib.loads(read(home + "/Cargo.toml").decode()) if os.path.isfile(home + "/Cargo.toml") else {}): home = os.path.dirname(home)
        crate = Crate(folder, manifest, table["workspace"], home)
        self.crates[crate.package] = crate
        asked = [other for user in list(self.crates.values()) for table in user.uses.values() for other in table.values() if other["package"] == use["package"]]
        crate.switch(set().union(use["features"], *(other["features"] for other in asked)) | ({"default"} if use["default"] and "default" in manifest.get("features", {}) else set()), self.crates)
        return self.library(crate.package)

    def adapted(self, command, kind, name):
        """🪝️ The compiler call as it runs; norm-crate-tests.py builds libraries and test programs instead."""
        return command

    def compile(self, crate, kind, name, root):
        externs = []
        uses = crate.externs(kind)
        if kind == "integration": uses = {**uses, crate.package: {"package": crate.package, "renamed": False}}
        for key, use in uses.items():
            own = use["package"] in self.crates
            if own and use["package"] == crate.package and kind == "test": continue
            file = self.library(use["package"]) if own else self.libraries.library(use["package"]) or self.rebuilt(use)
            own = use["package"] in self.crates
            if not file: return self.skip(crate, kind, self.causes[use["package"]] if own else f"the build folder holds no library {use['package']} that fits the others")
            called = key.replace("-", "_") if use["renamed"] else self.crates[use["package"]].name if own else os.path.basename(file)[3:].rsplit(".", 1)[0].rsplit("-", 1)[0]
            externs += ["--extern", f"{called}={file}"]
        version = {"CARGO_PKG_VERSION": "0.0.0", "CARGO_PKG_VERSION_MAJOR": "0", "CARGO_PKG_VERSION_MINOR": "0", "CARGO_PKG_VERSION_PATCH": "0"}
        environment = {**os.environ, **version, "CARGO_MANIFEST_DIR": crate.folder, "CARGO_PKG_NAME": crate.package, "CARGO_CRATE_NAME": name}
        out = f"{OUT}/lib{name}.rmeta" if kind == "lib" else f"{SCRATCH}/test-{name}.rmeta"
        command = [RUSTC, "--edition", crate.edition, "--crate-name", name, "--crate-type", "lib", "--emit", "metadata", "-o", out, "--cap-lints", "allow", "-C", "metadata=" + kind, "--error-format", "short", *[part for f in sorted(crate.features) for part in ("--cfg", f'feature="{f}"')], *(["--test"] if kind != "lib" else []), root, *externs, "-L", "dependency=" + OUT, *[part for folder in self.libraries.folders() for part in ("-L", "dependency=" + folder)]]
        command = self.adapted(command, kind, name)
        for _ in range(40):
            log = open(SCRATCH + "/log", "w+b")
            pause_for_a_starting_run()
            process = subprocess.Popen(command, stdout=log, stderr=log, env=environment, cwd=crate.folder)
            _, status, usage = os.wait4(process.pid, 0); process.returncode = os.waitstatus_to_exitcode(status)
            log.seek(0); text = log.read().decode(errors="replace")
            self.peak = max(self.peak, (usage.ru_maxrss // 1048576, name))
            missing = [os.path.relpath(os.path.normpath(os.path.join(crate.folder, path)), TREE) for path in re.findall(r"couldn't read `([^`]+)`", text) + re.findall(re.escape(TREE) + r"/[^\s`'\":]+", text)] + re.findall(r"(?<=[\s`'\"])((?:🧰️framework|✏️s)/[^\s`'\":;]+)", text)
            brought = [path for path in missing if frozen(path)]
            if process.returncode == 0 or not brought: break
            follow(brought)
        self.targets += 1
        if process.returncode == 0: return True
        lost = re.findall(r"error(?:\[E046[0-3]\])?: ((?:found possibly newer version|can't find crate|found crates|only metadata stub)[^\n]*)", text)
        gone = [file for _, file in self.libraries.chosen.values() if not os.path.exists(file)]
        if gone: return self.skip(crate, kind, f"a run removed {len(gone)} libraries from the build folder during the check; repeat it")
        if lost: return self.skip(crate, kind, "the libraries of the build folder do not fit: " + lost[0][:160])
        lines = [line for line in text.splitlines() if re.search(r": error(\[E\d+\])?: ", line) or line.startswith(("error", "thread 'rustc'"))]
        real = [line for line in lines if not re.match(r"error: (aborting|could not compile)", line)]
        for line in real or [f"{name}: rustc ended with {process.returncode}: {text[-300:]}"]:
            place = re.match(r"(/.*?):(\d+:\d+): (.*)", line)
            line = f"{shown(place[1])}:{place[2]}: {place[3]}" if place else f"{crate.package}: {line}"
            if undeclared := self.undeclared(crate, kind, line): line += undeclared
            if line not in self.errors: self.errors.add(line); print(line, flush=True)
        return False


def main():
    os.makedirs(OUT)
    base = gather()
    for marker in ("📋️build-owners.json", "📋️project.json", "🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🔣️mutation-authority.json"): frozen(marker)
    follow([os.path.relpath(os.path.join(directory, file), TREE) for directory, _, files in os.walk(TREE) for file in files])
    crates = crates_of(base)
    named = [PREFIX if crate in ("root", PREFIX) else crate if crate.startswith(PREFIX) else f"{PREFIX}-{crate}" for crate in ASKED]
    if unknown := [name for name in named if name not in crates]: sys.exit("unknown crate " + ", ".join(unknown) + "; crates: " + " ".join(sorted(name[len(PREFIX) + 1:] or "root" for name in crates)))
    wanted = named or sorted(crates)
    libraries = Libraries()
    if not libraries.chosen: print("NOT CHECKED: the build folder holds no complete set of norm libraries; repeat after the next run"); sys.exit(3)
    checker = Checker(crates, libraries)
    for name in wanted:
        crate = crates[name]
        if not checker.library(name): continue
        if crate.manifest.get("lib", {}).get("test", True): checker.compile(crate, "test", crate.name, crate.root)
        for test, root in crate.tests: checker.compile(crate, "integration", test.replace("-", "_"), root)
    for package, crate in checker.crates.items():
        if not package.startswith(PREFIX) and checker.state.get(package): print("NOTE checked from the frozen sources, no library in the build folder:", package)
    for reason, names in checker.unchecked.items(): print(f"NOT CHECKED, {reason}: {', '.join(names)}")
    others = sum(1 for name in crates if name.startswith(PREFIX) and name not in wanted)
    if others: print(f"NOTE only the tests of the named crates were checked, not those of {others} other crates")
    skipped = sum(map(len, checker.unchecked.values()))
    print(f"{NORM}: {len(checker.errors)} errors, {checker.targets} targets compiled, {skipped} not checked; peak {checker.peak[0]} MB ({checker.peak[1]})")
    sys.exit(1 if checker.errors else 3 if checker.unchecked else 0)


main()
