"""🦀️ Asks the compiler everything about the crates a failed component build never compiled: each is compiled to metadata only
(`rustc --emit=metadata`, wasm32-wasip2) against the finished libraries of that build's lane, in dependency order, keeping
going past failures (only dependants of a failed crate are skipped). Changed crates, their dependants and every crate the
lane holds no library for are compiled. `python3 interim-rustc-check.py <tree> <lane> <out> [<changed file>...]`; ROOT=<package> names the component (default the procedural one)."""
import concurrent.futures as pool, glob, json, os, re, subprocess, sys, threading

tree, lane, out = map(os.path.abspath, sys.argv[1:4])
changed_files = sys.argv[4:]
here = os.path.dirname(os.path.abspath(__file__))
rustc = glob.glob("/Users/ueli/Documents/semio/.cache/b/t/m/r/*/toolchains/*/bin/rustc")[0]
source = open(os.path.join(here, "interim-impact.py"), encoding="utf-8").read().split("results = {}")[0]
source = source.replace("capture, work = os.path.abspath(sys.argv[1]), sys.argv[2]", "capture, work = tree, ''").replace("here = os.path.dirname(os.path.abspath(__file__))", "").replace("graphs = {}", "")
g = {"tree": tree, "here": here, "__name__": "g"}
exec("import collections, glob, json, os, re, sys\n" + source, g)
packages, texts, sections, dependencies = g["packages"], g["texts"], g["sections"], g["dependencies"]
os.makedirs(out, exist_ok=True)


def applies(expression):
    """🎯️ Whether a `cfg(...)` expression holds for wasm32-wasip2."""
    facts = {("target_arch", "wasm32"), ("target_os", "wasi"), ("target_env", "p2"), ("target_family", "wasm")}
    tokens = re.findall(r'[A-Za-z_0-9]+|"[^"]*"|[(),=]', expression)

    def read(at):
        word = tokens[at]
        if word in ("all", "any", "not", "cfg"):
            values, at = [], at + 2
            while tokens[at] != ")":
                value, at = read(at)
                values.append(value)
                at += tokens[at] == ","
            return ({"all": all, "any": any, "cfg": all}.get(word, lambda v: not v[0]))(values), at + 1
        if at + 1 < len(tokens) and tokens[at + 1] == "=":
            return (word, tokens[at + 2].strip('"')) in facts, at + 3
        return False, at + 1

    return read(0)[0]


def for_wasm(text):
    kept, keep = [], True
    for line in text.splitlines():
        header = re.match(r"\s*\[+(.+?)\]+\s*(#.*)?$", line)
        if header:
            target = re.match(r"target\.(.+)\.(?:dev-|build-)?dependencies", header[1])
            keep = True
            if target:
                condition = target[1].strip("'\"")
                keep = condition == "wasm32-wasip2" or (condition.startswith("cfg(") and applies(condition))
        if keep:
            kept.append(line)
    return "\n".join(kept)


for one in list(texts):
    texts[one] = for_wasm(texts[one])
for name, path in packages.items():
    if re.search(r"^proc-macro\s*=\s*true", texts[path], re.M):
        texts[path] = re.sub(r"(?ms)^\[(?:target\.[^\n]*\.)?dependencies[^\n]*\]\n.*?(?=^\[|\Z)", "", texts[path])


def field(name, section, key):
    for header, lines in sections(texts[packages[name]]):
        if header == section:
            for line in lines:
                found = re.match(key + r'\s*=\s*(.*)', line)
                if found:
                    return found[1].strip()
    return None


def lib_name(name):
    value = field(name, "lib", "name")
    return value.strip('"') if value else name.replace("-", "_")


def proc_macro(name):
    return field(name, "lib", "proc-macro") == "true"


def entry(name):
    value = field(name, "lib", "path")
    return os.path.normpath(os.path.join(os.path.dirname(packages[name]), value.strip('"') if value else "src/lib.rs"))


artifacts = {"wasm": collections.defaultdict(list), "host": collections.defaultdict(list)} if False else None
import collections
artifacts = {"wasm": collections.defaultdict(list), "host": collections.defaultdict(list)}
folders = {"wasm": set(), "host": set()}
for kind, root in (("wasm", os.path.join(lane, "wasm32-wasip2", "prototype", "build")), ("host", os.path.join(lane, "prototype", "build"))):
    for path in glob.glob(glob.escape(root) + "/*/*/out/lib*"):
        match = re.match(r"lib(\w+?)-[0-9a-f]{16}\.(rmeta|rlib|dylib)$", os.path.basename(path))
        if match:
            artifacts[kind][match[1]].append(path)
            folders[kind].add(os.path.dirname(path))


def artifact(kind, name):
    found = artifacts[kind].get(name, [])
    for suffix in (".dylib", ".rmeta", ".rlib"):
        picks = [path for path in found if path.endswith(suffix)]
        if picks:
            return max(picks, key=os.path.getmtime)
    return None


def externs_of(name):
    path, found = packages[name], []
    owner = g["workspace_of"](path)
    for header, lines in sections(texts[path]):
        if not re.fullmatch(r"(?:target\..+\.)?dependencies(?:\..+)?", header):
            continue
        for key, specification in dependencies("[" + header + "]\n" + "\n".join(lines), re.escape(header).replace("\\.", r"\.") if "." not in header else r"(?:target\..+\.)?dependencies"):
            if re.search(r"\bworkspace\s*=\s*true", specification):
                specification = g["named_by"](owner).get(key, "") + (" optional = true" if re.search(r"optional\s*=\s*true", specification) else "")
            package = re.search(r'\bpackage\s*=\s*"([^"]+)"', specification)
            real = package[1] if package else key
            local = real in packages
            library = lib_name(real) if local else real.replace("-", "_")
            alias = key.replace("-", "_") if package else library
            found.append((alias, real, library, local, bool(re.search(r"optional\s*=\s*true", specification))))
    return found


def declared_features(name):
    found = {}
    for header, lines in sections(texts[packages[name]]):
        if header == "features":
            joined = " ".join(lines)
            for match in re.finditer(r'"?([A-Za-z0-9_-]+)"?\s*=\s*\[([^\]]*)\]', joined):
                found[match[1]] = re.findall(r'"([^"]+)"', match[2])
    return found


def edges_of(name):
    """📥️ Every normal dependency with its key, optionality, requested features and whether it takes the default ones."""
    path, found = packages[name], []
    owner = g["workspace_of"](path)
    for header, lines in sections(texts[path]):
        single = re.fullmatch(r"(?:target\..+\.)?dependencies\.\"?([A-Za-z0-9_-]+)\"?", header)
        if single:
            entries = [(single[1], " ".join(lines))]
        elif re.fullmatch(r"(?:target\..+\.)?dependencies", header):
            entries = []
            for line in lines:
                match = re.match(r'"?([A-Za-z0-9_-]+)"?(\.workspace)?\s*=\s*(.*)', line)
                if match:
                    entries.append((match[1], ("workspace = " if match[2] else "") + match[3]))
        else:
            continue
        for key, specification in entries:
            optional = bool(re.search(r"optional\s*=\s*true", specification))
            if re.search(r"\bworkspace\s*=\s*true", specification):
                specification = g["named_by"](owner).get(key, "") + " " + specification
            package = re.search(r'\bpackage\s*=\s*"([^"]+)"', specification)
            listed = [one for block in re.findall(r"features\s*=\s*\[([^\]]*)\]", specification) for one in re.findall(r'"([^"]+)"', block)]
            defaults = not re.search(r"default-features\s*=\s*false", specification)
            found.append((key, package[1] if package else key, bool(package), optional, listed, defaults))
    return found


depends = {}
active = collections.defaultdict(set)
enabled = collections.defaultdict(set)
root = os.environ.get("ROOT", "semio-hub-procedural-component")
active[root].add("default")
members, queue = {root}, [root]
while queue:
    name = queue.pop()
    depends.setdefault(name, edges_of(name))
    table = declared_features(name)
    grow = list(active[name])
    forwarded = collections.defaultdict(set)
    while grow:
        one = grow.pop()
        for item in table.get(one, []):
            if item.startswith("dep:"):
                enabled[name].add(item[4:])
            elif "/" in item:
                key, _, feature = item.partition("/")
                if not key.endswith("?"):
                    enabled[name].add(key)
                forwarded[key.rstrip("?")].add(feature)
            elif item not in active[name]:
                active[name].add(item)
                grow.append(item)
        if one not in table:
            enabled[name].add(one)
    for key, real, _, optional, listed, defaults in depends[name]:
        if optional and key not in enabled[name] or real not in packages:
            continue
        wanted = set(listed) | forwarded.get(key, set()) | ({"default"} if defaults else set())
        if real not in members or wanted - active[real]:
            active[real] |= wanted
            members.add(real)
            queue.append(real)


def externs_of(name):
    found = []
    for key, real, renamed, optional, _, _ in depends[name]:
        if optional and key not in enabled[name]:
            continue
        local = real in packages
        library = lib_name(real) if local else real.replace("-", "_")
        found.append((key.replace("-", "_") if renamed else library, real, library, local, optional))
    return found


externs = {name: externs_of(name) for name in members}
reverse = collections.defaultdict(set)
for name in members:
    for _, real, _, local, _ in externs[name]:
        if local:
            reverse[real].add(name)
owners = collections.defaultdict(set)
for name in members:
    for file in g["sources"](name):
        owners[os.path.relpath(file, tree)].add(name)
dirty = {name for file in changed_files for name in owners.get(file, ())}
dirty |= {name for name in members if not proc_macro(name) and artifact("wasm", lib_name(name)) is None and artifact("host", lib_name(name)) is None}
queue = list(dirty)
while queue:
    for one in reverse[queue.pop()] - dirty:
        if proc_macro(one):
            continue
        dirty.add(one)
        queue.append(one)
print(f"{len(members)} crates in the component, {len(dirty)} to compile", flush=True)
def command(name):
    args = [rustc, "--crate-name", lib_name(name), "--edition", "2021", entry(name), "--crate-type", "lib", "--emit=metadata", "-o", os.path.join(out, f"lib{lib_name(name)}.rmeta"), "--target", "wasm32-wasip2", "-C", "metadata=interim", "--cap-lints", "allow", "-Z", "share-generics=yes", "--error-format", "human", "--diagnostic-width", "200"]
    for one in sorted(active[name] & set(declared_features(name))):
        args += ["--cfg", f'feature="{one}"']
    missing = []
    for alias, real, library, local, optional in externs[name]:
        if local and real in dirty and not proc_macro(real):
            args += ["--extern", f"{alias}={os.path.join(out, f'lib{library}.rmeta')}"]
            continue
        macro = local and proc_macro(real)
        path = artifact("host", library) if macro else artifact("wasm", library) or artifact("host", library)
        if path:
            args += ["--extern", f"{alias}={path}"]
        elif not optional:
            missing.append(real)
    args += ["-L", f"dependency={out}"]
    for kind in ("wasm", "host"):
        for folder in sorted(folders[kind]):
            args += ["-L", f"dependency={folder}"]
    return args, missing


results, lock = {}, threading.Lock()


def compile_one(name):
    args, missing = command(name)
    listed = os.path.join(out, lib_name(name) + ".args")
    open(listed, "w", encoding="utf-8").write("\n".join(args[1:]))
    version = (field(name, "package", "version") or '"0.1.0"').strip('"')
    version = "0.1.0" if version.startswith("{") else version
    environment = {**os.environ, "CARGO_MANIFEST_DIR": os.path.dirname(packages[name]), "CARGO_PKG_NAME": name, "CARGO_CRATE_NAME": lib_name(name), "CARGO_PKG_VERSION": version, "CARGO_PKG_VERSION_MAJOR": "0", "CARGO_PKG_VERSION_MINOR": "1", "CARGO_PKG_VERSION_PATCH": "0", "RUSTC_BOOTSTRAP": "1"}
    runs = glob.glob(os.path.join(glob.escape(lane), "wasm32-wasip2", "prototype", "build", name, "*", "run", "out"))
    if runs:
        environment["OUT_DIR"] = max(runs, key=os.path.getmtime)
    done = subprocess.run([rustc, "@" + listed], cwd=tree, env=environment, capture_output=True, text=True)
    return done.returncode, done.stderr, missing


waiting = set(dirty)
with pool.ThreadPoolExecutor(int(os.environ.get("JOBS", "3"))) as workers:
    running = {}
    while waiting or running:
        for name in sorted(waiting):
            needs = {real for _, real, _, local, _ in externs[name] if local and real in dirty}
            if any(results.get(one, "") in ("failed", "skipped") for one in needs):
                results[name] = "skipped"
                waiting.discard(name)
            elif all(results.get(one) == "ok" for one in needs):
                running[workers.submit(compile_one, name)] = name
                waiting.discard(name)
        if not running:
            break
        done, _ = pool.wait(running, return_when=pool.FIRST_COMPLETED)
        for future in done:
            name = running.pop(future)
            code, errors, missing = future.result()
            results[name] = "ok" if code == 0 else "failed"
            if code:
                open(os.path.join(out, lib_name(name) + ".err"), "w", encoding="utf-8").write(errors)
                first = [line for line in errors.splitlines() if line.startswith("error")][:4]
                print(f"FAILED {name} (missing libraries {missing[:4]}): {first}", flush=True)
            count = len([1 for value in results.values() if value == "ok"])
            if count % 20 == 0 and code == 0:
                print(f"{count} ok", flush=True)
tally = collections.Counter(results.values())
print(f"DONE {dict(tally)} of {len(dirty)}; never ready: {len(waiting)}")
