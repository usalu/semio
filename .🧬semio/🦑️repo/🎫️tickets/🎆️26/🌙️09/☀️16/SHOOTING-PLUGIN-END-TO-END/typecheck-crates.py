"""🩺 Type-checks selected crates with plain rustc, outside cargo's build directory.

Usage: typecheck-crates.py TRIPLE CRATE… [--tests] [--link] [--run] [--workspace Cargo.toml] [--refresh] [--metadata-only] [--list]
--run links the test binaries, runs each in its package folder and lists failing tests.
Only changed crates and their dependants are compiled again; outputs stay under 🗑️generated/typecheck."""
import argparse, glob, hashlib, json, os, re, shutil, subprocess, sys, time

TICKET = os.path.dirname(os.path.abspath(__file__))
ROOT = TICKET.split(os.sep + ".🧬semio" + os.sep)[0]
OUT = os.path.join(TICKET, "🗑️generated", "typecheck")
TOOLCHAIN = os.path.expanduser("~/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin")
RUSTC = os.path.join(TOOLCHAIN, "rustc")
BUN = os.path.expanduser("~/.local/share/semio/launcher/bin/bun")


def sha(value):
    return hashlib.sha1(json.dumps(value, sort_keys=True).encode()).hexdigest()[:16]


def read_toml(path):
    script = "console.log(JSON.stringify(Bun.TOML.parse(require('fs').readFileSync(process.argv[1],'utf8'))))"
    return json.loads(subprocess.check_output([BUN, "-e", script, "--", path]))


def repo_cargo(arguments):
    command = ["repo", "--language=en", "cargo", "--store=shared", "--configuration=prototype", "--"] + arguments
    return subprocess.run(command, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.PIPE, universal_newlines=True)


def load_metadata(manifest, refresh):
    cache = os.path.join(OUT, "metadata", sha(manifest) + ".json")
    if os.path.exists(cache) and not refresh:
        with open(cache) as handle:
            data = json.load(handle)
        stamp = os.path.getmtime(cache)
        if all(os.path.exists(p["manifest_path"]) and os.path.getmtime(p["manifest_path"]) < stamp for p in data["packages"]):
            return data
    lock = os.path.join(OUT, "locks", sha(manifest), "Cargo.lock")
    os.makedirs(os.path.dirname(lock), exist_ok=True)
    original = os.path.join(os.path.dirname(manifest), "Cargo.lock")
    if not os.path.exists(lock) and os.path.exists(original):
        shutil.copy(original, lock)
    shared = ["--manifest-path", manifest, "--offline", "--config", 'resolver.lockfile-path="%s"' % lock]
    query = ["metadata", "--format-version", "1"] + shared
    result = repo_cargo(query)
    if result.returncode and "lock file" in result.stderr:
        repo_cargo(["update", "--workspace"] + shared)
        result = repo_cargo(query)
    if result.returncode or not result.stdout.strip():
        sys.exit("cargo metadata failed for %s:\n%s" % (manifest, result.stderr[-4000:]))
    os.makedirs(os.path.dirname(cache), exist_ok=True)
    with open(cache, "w") as handle:
        handle.write(result.stdout)
    return json.loads(result.stdout)


def split_arguments(text):
    parts, depth, start = [], 0, 0
    for index, char in enumerate(text):
        depth += {"(": 1, ")": -1}.get(char, 0)
        if char == "," and depth == 0:
            parts.append(text[start:index])
            start = index + 1
    parts.append(text[start:])
    return [part.strip() for part in parts if part.strip()]


class Platform:
    def __init__(self, triple, flags):
        self.triple, self.flags = triple, flags
        cfgs = [flags[i + 1] for i, flag in enumerate(flags[:-1]) if flag == "--cfg"]
        printed = subprocess.check_output([RUSTC, "--print", "cfg", "--target", triple], universal_newlines=True).split("\n")
        self.cfg = {}
        for line in printed + cfgs:
            if line:
                key, _, value = line.partition("=")
                self.cfg.setdefault(key, set()).add(value.strip('"'))

    def matches(self, expression):
        if expression is None:
            return True
        if not expression.startswith("cfg("):
            return expression == self.triple
        return self.evaluate(expression[4:-1].strip())

    def evaluate(self, text):
        for name, combine in (("all(", all), ("any(", any)):
            if text.startswith(name):
                return combine([self.evaluate(part) for part in split_arguments(text[len(name):-1])])
        if text.startswith("not("):
            return not self.evaluate(text[4:-1].strip())
        key, equals, value = text.partition("=")
        key = key.strip()
        return value.strip().strip('"') in self.cfg.get(key, ()) if equals else key in self.cfg


class Checker:
    def __init__(self, options):
        self.options = options
        config = read_toml(os.path.join(ROOT, ".cargo", "config.toml"))
        self.environment = {}
        for key, value in config.get("env", {}).items():
            if isinstance(value, dict):
                value = os.path.join(ROOT, value["value"]) if value.get("relative") else value["value"]
            self.environment[key] = value
        host = next(line.split()[1] for line in subprocess.check_output([RUSTC, "-vV"], universal_newlines=True).split("\n") if line.startswith("host:"))
        common = config.get("build", {}).get("rustflags", [])
        flags = config.get("target", {}).get(options.triple, {}).get("rustflags", common)
        self.cross = options.triple != host
        self.target = Platform(options.triple, flags)
        self.host = Platform(host, [] if self.cross else flags)
        self.store = os.path.join(OUT, options.triple + ("-link" if options.link else ""))
        self.units = {}
        self.order = []
        self.resolved = None

    def platform(self, host):
        return self.host if host or not self.cross else self.target

    def directory(self, host, kind="deps"):
        path = os.path.join(self.store, "host" if host and self.cross else "target", kind)
        os.makedirs(path, exist_ok=True)
        return path

    def select_workspace(self):
        data = load_metadata(os.path.abspath(self.options.workspace or os.path.join(ROOT, "Cargo.toml")), self.options.refresh)
        self.packages = {p["id"]: p for p in data["packages"]}
        self.nodes = {n["id"]: n for n in data["resolve"]["nodes"]}
        self.by_name = {}
        for package in data["packages"]:
            self.by_name.setdefault(package["name"], []).append(package["id"])
        if self.cross:
            self.resolve_target_features()

    def resolve_target_features(self):
        """🎯️ Narrows the workspace-wide feature union of cargo metadata to what cargo resolves for the target triple."""
        manifest = os.path.abspath(self.options.workspace or os.path.join(ROOT, "Cargo.toml"))
        lock = os.path.join(OUT, "locks", sha(manifest), "Cargo.lock")
        arguments = ["tree", "--manifest-path", manifest, "--offline", "--config", 'resolver.lockfile-path="%s"' % lock, "--target", self.options.triple, "-e", "normal,build", "--prefix", "none", "-f", "{p}|{f}"]
        for name in self.options.crates:
            arguments += ["-p", name]
        cache = os.path.join(OUT, "metadata", sha(arguments) + ".tree")
        stamp = os.path.getmtime(cache) if os.path.exists(cache) else 0
        if self.options.refresh or not stamp or any(os.path.getmtime(p["manifest_path"]) > stamp for p in self.packages.values() if os.path.exists(p["manifest_path"])):
            result = repo_cargo(arguments)
            if result.returncode:
                sys.exit("cargo tree failed:\n" + result.stderr[-4000:])
            with open(cache, "w") as handle:
                handle.write(result.stdout)
        with open(cache) as handle:
            printed = handle.read()
        self.resolved = {}
        for line in printed.split("\n"):
            found = re.match(r"(\S+) v(\S+).*\|([^|]*?)(?: \(\*\))?$", line)
            if found:
                self.resolved.setdefault((found.group(1), found.group(2)), set()).update(f for f in found.group(3).split(",") if f)
        for identifier, package in self.packages.items():
            features = self.resolved.get((package["name"], package["version"]))
            if features is not None and identifier in self.nodes:
                self.nodes[identifier]["features"] = sorted(features)

    def crate_target(self, package, kinds):
        return next((t for t in package["targets"] if set(t["kind"]) & kinds), None)

    def library(self, identifier):
        return self.crate_target(self.packages[identifier], {"lib", "rlib", "cdylib", "staticlib", "dylib", "proc-macro"})

    def dependencies(self, identifier, host, sections):
        platform, edges = self.platform(host), []
        for dependency in self.nodes[identifier]["deps"]:
            package = self.packages[dependency["pkg"]]
            if self.resolved is not None and not host and (package["name"], package["version"]) not in self.resolved:
                continue
            if any(kind["kind"] in sections and platform.matches(kind["target"]) for kind in dependency["dep_kinds"]):
                edges.append((dependency["name"], dependency["pkg"]))
        return edges

    def add(self, key, unit):
        self.units[key] = unit
        self.order.append(key)
        return key

    def library_unit(self, identifier, host):
        target = self.library(identifier)
        macro = "proc-macro" in target["kind"]
        host = (host or macro) if self.cross else False
        key = (identifier, "lib", host)
        if key not in self.units:
            self.units[key] = None
            script = self.script_unit(identifier, host)
            edges = [(name, self.library_unit(pkg, host)) for name, pkg in self.dependencies(identifier, host, (None,)) if self.library(pkg)]
            self.add(key, {"package": identifier, "target": target, "host": host, "role": "proc-macro" if macro else "lib", "edges": edges, "script": script})
        if self.units[key] is None:
            sys.exit("dependency cycle at %s" % identifier)
        if macro:
            self.need_link(key)
        return key

    def need_link(self, key):
        unit = self.units[key]
        if not unit.get("linked"):
            unit["linked"] = True
            for _, edge in unit["edges"]:
                self.need_link(edge)

    def script_unit(self, identifier, host):
        package = self.packages[identifier]
        target = self.crate_target(package, {"custom-build"})
        if not target:
            return None
        key = (identifier, "run", host)
        if key not in self.units:
            compile_key = (identifier, "script", self.cross)
            if compile_key not in self.units:
                edges = [(name, self.library_unit(pkg, self.cross)) for name, pkg in self.dependencies(identifier, True, ("build",)) if self.library(pkg)]
                self.add(compile_key, {"package": identifier, "target": target, "host": self.cross, "role": "script", "edges": edges, "script": None})
                self.need_link(compile_key)
            linked = [self.script_unit(pkg, host) for _, pkg in self.dependencies(identifier, host, (None,)) if self.packages[pkg].get("links")]
            self.add(key, {"package": identifier, "host": host, "role": "run", "edges": [("", compile_key)] + [("", k) for k in linked if k], "script": None})
        return key

    def harnessed(self, package, target):
        with open(package["manifest_path"]) as handle:
            sections = re.split(r"(?m)^(?=\[)", handle.read())
        for section in sections:
            if re.search(r"(?m)^harness\s*=\s*false", section) and re.search(r'(?m)^name\s*=\s*"%s"' % re.escape(target["name"]), section):
                return False
        return True

    def root_units(self, name):
        identifiers = [i for i in self.by_name.get(name, []) if i in self.nodes]
        if len(identifiers) != 1:
            sys.exit("crate %s: %d matches in the workspace" % (name, len(identifiers)))
        identifier = identifiers[0]
        package, roots = self.packages[identifier], []
        if self.library(identifier):
            roots.append(self.library_unit(identifier, False))
        features = set(self.nodes[identifier]["features"])
        for target in package["targets"]:
            kind = target["kind"][0]
            if kind in ("example", "bench", "custom-build") or not set(target.get("required-features", [])) <= features:
                continue
            is_library = self.library(identifier) is target
            if kind == "bin" or (self.options.tests and target["test"] and self.harnessed(package, target)):
                testing = self.options.tests and target["test"]
                sections = (None, "dev") if self.options.tests else (None,)
                edges = [(n, self.library_unit(p, False)) for n, p in self.dependencies(identifier, False, sections) if self.library(p) and p != identifier]
                if not is_library and self.library(identifier):
                    edges.append((self.library(identifier)["name"].replace("-", "_"), self.library_unit(identifier, False)))
                key = (identifier, "test:" + target["name"] if testing else "bin:" + target["name"], False)
                if key not in self.units:
                    self.add(key, {"package": identifier, "target": target, "host": False, "role": "test" if testing else "bin", "edges": edges, "script": self.script_unit(identifier, False)})
                    if self.options.link:
                        self.need_link(key)
                roots.append(key)
        return roots

    def package_environment(self, package):
        version = package["version"]
        core, _, pre = version.split("+")[0].partition("-")
        major, minor, patch = core.split(".")
        environment = dict(self.environment)
        environment.update(
            CARGO_MANIFEST_DIR=os.path.dirname(package["manifest_path"]), CARGO_MANIFEST_PATH=package["manifest_path"],
            CARGO_PKG_NAME=package["name"], CARGO_PKG_VERSION=version, CARGO_PKG_VERSION_MAJOR=major,
            CARGO_PKG_VERSION_MINOR=minor, CARGO_PKG_VERSION_PATCH=patch, CARGO_PKG_VERSION_PRE=pre,
            CARGO_PKG_AUTHORS=":".join(package.get("authors") or []), CARGO_PKG_DESCRIPTION=package.get("description") or "",
            CARGO_PKG_HOMEPAGE=package.get("homepage") or "", CARGO_PKG_REPOSITORY=package.get("repository") or "",
            CARGO_PKG_LICENSE=package.get("license") or "", CARGO_PKG_RUST_VERSION=package.get("rust_version") or "", CARGO=os.path.join(TOOLCHAIN, "cargo"),
        )
        return environment

    def closure(self, key, seen):
        for _, edge in self.units[key]["edges"]:
            if edge not in seen:
                seen.add(edge)
                self.closure(edge, seen)
        return seen

    def run_script(self, key, unit):
        package, host = self.packages[unit["package"]], unit["host"]
        compiled = self.results[unit["edges"][0][1]]["binary"]
        platform = self.platform(host)
        output = os.path.join(self.directory(host, "build"), sha(key), "out")
        os.makedirs(output, exist_ok=True)
        environment = self.package_environment(package)
        environment.update(OUT_DIR=output, TARGET=platform.triple, HOST=self.host.triple, PROFILE="debug", OPT_LEVEL="0", DEBUG="false",
                           NUM_JOBS="1", RUSTC=RUSTC, RUSTDOC=os.path.join(TOOLCHAIN, "rustdoc"), CARGO_ENCODED_RUSTFLAGS="\x1f".join(platform.flags))
        for name, values in platform.cfg.items():
            environment["CARGO_CFG_" + name.upper().replace("-", "_")] = ",".join(sorted(v for v in values if v))
        for feature in self.nodes[unit["package"]]["features"]:
            environment["CARGO_FEATURE_" + feature.upper().replace("-", "_")] = "1"
        for _, edge in unit["edges"][1:]:
            links = self.packages[self.units[edge]["package"]]["links"]
            for name, value in self.results[edge]["metadata"]:
                environment["DEP_%s_%s" % (links.upper().replace("-", "_"), name.upper().replace("-", "_"))] = value
        if package.get("links"):
            environment["CARGO_MANIFEST_LINKS"] = package["links"]
        stamp = sha([self.results[edge]["stamp"] for _, edge in unit["edges"]] + [sorted(environment.items())])
        previous = self.stamps.get(sha(key))
        if previous and previous["inputs"] == stamp and self.unchanged(previous):
            return previous
        started = time.time()
        completed = subprocess.run([compiled], cwd=os.path.dirname(package["manifest_path"]), env=dict(os.environ, **environment), stdout=subprocess.PIPE, stderr=subprocess.PIPE, universal_newlines=True)
        if completed.returncode:
            return {"error": completed.stdout[-3000:] + completed.stderr[-3000:]}
        record = {"inputs": stamp, "cfg": [], "env": {"OUT_DIR": output}, "libs": [], "search": [], "arguments": [], "metadata": [], "files": {}}
        watched = []
        for line in completed.stdout.split("\n"):
            matched = re.match(r"cargo::?([a-z0-9-]+)=(.*)", line)
            if not matched:
                continue
            name, value = matched.groups()
            if name == "rustc-cfg":
                record["cfg"].append(value)
            elif name == "rustc-env":
                variable, _, content = value.partition("=")
                record["env"][variable] = content
            elif name == "rustc-link-lib":
                record["libs"].append(value)
            elif name == "rustc-link-search":
                record["search"].append(value)
            elif name.startswith("rustc-link-arg"):
                record["arguments"].append(value)
            elif name == "rerun-if-changed":
                watched.append(os.path.join(os.path.dirname(package["manifest_path"]), value))
            elif name == "metadata":
                variable, _, content = value.partition("=")
                record["metadata"].append((variable, content))
            elif not name.startswith(("rerun-", "rustc-check", "warning")):
                record["metadata"].append((name, value))
        record["files"] = self.stats(watched, started)
        record["stamp"] = sha([stamp, record["files"], record["cfg"], record["env"], record["libs"], record["metadata"]])
        return record

    def stats(self, paths, started):
        files = {}
        for path in paths:
            try:
                status = os.stat(path)
            except OSError:
                continue
            files[path] = [status.st_mtime_ns if status.st_mtime < started else 0, status.st_size]
        return files

    def unchanged(self, record):
        for path, (mtime, size) in record["files"].items():
            try:
                status = os.stat(path)
            except OSError:
                return False
            if status.st_mtime_ns != mtime or status.st_size != size:
                return False
        return not record.get("output") or os.path.exists(record["output"])

    def compile(self, key, unit):
        package, target, host, role = self.packages[unit["package"]], unit["target"], unit["host"], unit["role"]
        directory = self.directory(host)
        identity = sha(key)
        name = target["name"].replace("-", "_")
        platform = self.platform(host)
        linked = unit.get("linked") or (self.options.link and role in ("lib", "test", "bin"))
        crate_type = {"proc-macro": "proc-macro", "script": "bin", "bin": "bin"}.get(role, "lib")
        if role == "script":
            name = "build_script_" + name
        command = [RUSTC, "--edition=" + target["edition"], "--crate-name", name, "--cap-lints=allow", "-Cembed-bitcode=no", "-Cdebuginfo=0",
                   "-Cdebug-assertions=on", "-Zunstable-options", "-Cmetadata=" + identity, "-Cextra-filename=-" + identity, "--out-dir", directory]
        command += ["--test"] if role == "test" else ["--crate-type", crate_type]
        if role == "test" and "proc-macro" in target["kind"]:
            command += ["--extern", "proc_macro"]
        if linked and role == "script":
            emit = "link"
        elif linked:
            emit = "link" if role in ("test", "bin") else "metadata,link"
        else:
            emit = "metadata"
        command.append("--emit=%s,dep-info" % emit)
        if role == "proc-macro":
            command += ["-Cprefer-dynamic", "--extern", "proc_macro"]
        if not (self.cross and unit["host"]) and role != "script" and role != "proc-macro":
            command += (["--target", platform.triple] if self.cross else []) + platform.flags
        elif not self.cross:
            command += platform.flags
        for feature in self.nodes[unit["package"]]["features"]:
            command += ["--cfg", 'feature="%s"' % feature]
        environment = self.package_environment(package)
        environment["CARGO_CRATE_NAME"] = name
        if role == "bin":
            environment["CARGO_BIN_NAME"] = target["name"]
        if role == "test" and "test" in target["kind"]:
            for binary in package["targets"]:
                if "bin" in binary["kind"]:
                    environment["CARGO_BIN_EXE_" + binary["name"]] = os.path.join(directory, binary["name"])
            environment["CARGO_TARGET_TMPDIR"] = self.directory(host, "tmp")
        if unit["script"]:
            script = self.results[unit["script"]]
            environment.update(script["env"])
            for cfg in script["cfg"]:
                command += ["--cfg", cfg]
            for library in script["libs"]:
                command += ["-l", library]
            if linked and role in ("test", "bin"):
                for argument in script["arguments"]:
                    command += ["-Clink-arg=" + argument]
        searches = []
        for member in self.closure(key, set()) | ({unit["script"]} if unit["script"] else set()):
            searches += self.results.get(member, {}).get("search", [])
        for search in sorted(set(searches)):
            command += ["-L", search]
        for extern, edge in unit["edges"]:
            record = self.results[edge]
            path = record["binary"] if linked and role in ("test", "bin", "script", "proc-macro") or self.units[edge]["role"] == "proc-macro" else record["output"]
            command += ["--extern", "%s=%s" % (extern, path)]
        for sub in ([False, True] if self.cross else [False]):
            command += ["-L", "dependency=" + self.directory(sub)]
        command.append(target["src_path"])
        stamp = sha([command, sorted(environment.items()), [self.results[edge]["stamp"] for _, edge in unit["edges"]], self.results[unit["script"]]["stamp"] if unit["script"] else None])
        previous = self.stamps.get(identity)
        if previous and previous["inputs"] == stamp and self.unchanged(previous):
            self.cached += 1
            return previous
        started = time.time()
        completed = subprocess.run(command, cwd=ROOT, env=dict(os.environ, **environment), stdout=subprocess.PIPE, stderr=subprocess.PIPE, universal_newlines=True)
        print("%-4s %6.1fs %s %s" % ("ok" if not completed.returncode else "FAIL", time.time() - started, role, name), flush=True)
        if completed.returncode:
            return {"error": completed.stderr}
        stem = os.path.join(directory, "%s-%s" % (name, identity))
        library = os.path.join(directory, "lib%s-%s" % (name, identity))
        if role == "proc-macro":
            binary = next(iter(glob.glob(library + ".dylib") + glob.glob(library + ".so") + glob.glob(os.path.join(directory, name + "-" + identity + ".dll"))), None)
            output = binary
        elif role in ("script", "bin", "test"):
            binary = stem + (".wasm" if platform.triple.startswith("wasm") and not (self.cross and host) else "")
            output = binary if linked else library + ".rmeta"
            if not linked:
                binary = None
        else:
            binary = library + ".rlib" if linked else None
            output = library + ".rmeta" if "metadata" in emit else binary
        sources = []
        dep_info = stem + ".d"
        if os.path.exists(dep_info):
            with open(dep_info) as handle:
                for line in handle:
                    if line.rstrip("\n").endswith(":") and not line.startswith("#"):
                        path = line.rstrip("\n")[:-1].replace("\\ ", " ")
                        sources.append(path if os.path.isabs(path) else os.path.join(ROOT, path))
        files = self.stats(sources, started)
        return {"inputs": stamp, "stamp": sha([stamp, files]), "files": files, "output": output, "binary": binary}

    def check(self):
        self.select_workspace()
        roots = []
        for name in self.options.crates:
            roots += self.root_units(name)
        if self.options.list:
            print(len(self.order), "units")
            return 0
        os.makedirs(self.store, exist_ok=True)
        state = os.path.join(self.store, "stamps.json")
        self.stamps = {}
        if os.path.exists(state):
            with open(state) as handle:
                self.stamps = json.load(handle)
        self.results, failed, skipped, self.cached = {}, [], [], 0
        for key in self.order:
            unit = self.units[key]
            needed = [edge for _, edge in unit["edges"]] + ([unit["script"]] if unit["script"] else [])
            if any(edge not in self.results for edge in needed):
                skipped.append(key)
                continue
            record = self.run_script(key, unit) if unit["role"] == "run" else self.compile(key, unit)
            if "error" in record:
                failed.append((key, record["error"]))
                self.stamps.pop(sha(key), None)
                continue
            rebuilt = self.stamps.get(sha(key)) is not record
            self.results[key] = record
            self.stamps[sha(key)] = record
            if rebuilt:
                with open(state, "w") as handle:
                    json.dump(self.stamps, handle)
        log = os.path.join(self.store, "errors.log")
        with open(log, "w") as handle:
            for key, error in failed:
                handle.write("===== %s %s\n%s\n" % (self.packages[key[0]]["name"], key[1], error))
        for key, error in failed:
            print("===== %s %s\n%s" % (self.packages[key[0]]["name"], key[1], error[:6000]))
        print("units %d, unchanged %d, failed %d, skipped %d, errors in %s" % (len(self.order), self.cached, len(failed), len(skipped), log))
        for name in sorted({"%s %s" % (self.packages[k[0]]["name"], k[1]) for k in skipped if k in roots}):
            print("skipped", name)
        for key in roots:
            if self.options.link and key in self.results and self.units[key]["role"] == "test":
                print("binary", self.packages[key[0]]["name"], key[1], self.results[key]["binary"])
        broken = self.run_tests(roots) if self.options.run else 0
        return 1 if failed or broken else 0

    def run_tests(self, roots):
        broken = 0
        for key in roots:
            if key not in self.results or self.units[key]["role"] != "test":
                continue
            package = self.packages[key[0]]
            environment = dict(os.environ, **self.package_environment(package))
            binary = self.results[key]["binary"]
            completed = subprocess.run([binary], cwd=os.path.dirname(package["manifest_path"]), env=environment, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, universal_newlines=True, errors="replace")
            with open(binary + ".log", "w") as handle:
                handle.write(completed.stdout)
            summary = re.findall(r"(?m)^test result: .*$", completed.stdout)
            print("run %s %s: exit %d %s %s" % (package["name"], key[1], completed.returncode, summary[-1] if summary else "no summary", binary + ".log"), flush=True)
            if completed.returncode:
                broken += 1
                details = completed.stdout.find("\nfailures:\n")
                print(completed.stdout[details if details >= 0 else -4000:][:8000], flush=True)
        return broken


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("triple")
    parser.add_argument("crates", nargs="*")
    parser.add_argument("--tests", action="store_true")
    parser.add_argument("--link", action="store_true")
    parser.add_argument("--run", action="store_true")
    parser.add_argument("--workspace")
    parser.add_argument("--refresh", action="store_true")
    parser.add_argument("--metadata-only", action="store_true")
    parser.add_argument("--list", action="store_true")
    options = parser.parse_args()
    options.link, options.tests = options.link or options.run, options.tests or options.run
    checker = Checker(options)
    if options.metadata_only:
        load_metadata(os.path.abspath(options.workspace or os.path.join(ROOT, "Cargo.toml")), options.refresh)
        return 0
    return checker.check()


if __name__ == "__main__":
    sys.exit(main())
