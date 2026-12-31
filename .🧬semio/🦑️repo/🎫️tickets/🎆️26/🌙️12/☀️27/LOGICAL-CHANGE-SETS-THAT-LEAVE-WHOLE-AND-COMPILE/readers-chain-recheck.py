"""🔁️ Right before the reader chain lands: asks all receiving machines anew for every file the chain writes and says whether a text of a machine's own exists that the chain does not know. A text is a machine's own when it is neither live's nor the chain's and no journal ever carried it; each found one is secured here. Also checks that the stages are the listed ones, that each listed own text still has its sum and is secured, and (without --texts-only) that every name the own files of g1-m02, m08, m11, m17 and m20 import from the three changed modules exists in the end state (relative, package aliases and re-exporting files). Exit 0: all of it holds. Exit 1: something differs. Exit 4: a machine was silent or a walk did not finish, so nothing is known about it. Reads only.
--texts-only: one read per machine, no walk and so no names; --list=<json of [machine, path, sum] rows> replaces the listed texts.
Usage, from anywhere: python3 -I readers-chain-recheck.py [--texts-only] [--list=<file>] [--limit=<minutes per walked machine, default 20>] [--since=dd.mm] | --self-test
@see readers-chain-2026-12-31.md, readers-chain-differences.md"""
import base64, glob, hashlib, importlib.util, json, os, posixpath, re, subprocess, sys, tempfile, time
from concurrent.futures import ThreadPoolExecutor
from urllib.parse import unquote

HERE = os.path.dirname(os.path.abspath(__file__)) + "/"
LIVE = HERE.split(".🧬semio/")[0]
HOME = os.path.expanduser("~/.local/share/semio/")
FILES = "🧰️framework/🔨️modules/📁️filesystem/🧾️observation/🔁️churn/📸️snapshot/"
CHECKOUT = "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/"
MODULES = [CHECKOUT + "🟦️.ts", CHECKOUT + "🔒️lock-settle/🟦️.ts", FILES + "🟦️.ts"]
STAGES = [("a-changing-tree-is-read-again-over-readers-stage", "bf7e3eeb0c38b7e6"), ("checkout-readers-of-m11-and-m20-stage", "2de90db59e2878ae"), ("a-step-reuses-only-the-same-files-over-readers-stage", "c0578f5c25e98316"), ("m03-tool-private-key-capture-over-readers-stage", "0e385b458e4de89b"), ("pairs-tree-visit-over-readers-stage", "b5bec66e3ba171d8")]
MACHINES = ["g1-" + m for m in "m02 m03 m06 m07 m08 m10 m11 m14 m15 m16 m17 m18 m20 m21 m22".split()]
WALKED = ["g1-m02", "g1-m08", "g1-m11", "g1-m17", "g1-m20"]
OWN = {
    ("g1-m02", FILES + "🟦️.ts"): "624bf84603fb68f01de4031dba25bfcfac55aa72e0373a27e1becd7cd3daa4e4",
    ("g1-m02", CHECKOUT + "🔒️lock-settle/🟦️.ts"): "172dd5849309367e4b0fd76e74d51542b7d4382fb59cb88a7fdcdfc5279aeefe",
    ("g1-m02", CHECKOUT + "🔒️lock-settle/🧬️schema/🔣️.json"): "e59e1010d287d7ebf2ff0f14246eb89dcbd8125ec45d685069fce89b17892121",
    ("g1-m02", CHECKOUT + "🟦️.ts"): "0507f81e591e0b837cca1f9c8c5c34fbb9612603241010c434dcc74171353e2c",
    ("g1-m03", CHECKOUT + "🔑️private-key/🟦️.ts"): "6b27fd100209554a6f77fbd97c67bdd181ea212954bbcbb4a4006a477a341816",
    ("g1-m03", CHECKOUT + "🔑️private-key/🧪️tests/🐍️.py"): "6eb6821dd8e1935625f5e4d1788518c4031515dcb875cc7041535fb9602fb2f6",
    ("g1-m03", CHECKOUT + "🔑️private-key/🧪️tests/🔣️.json"): "376746859502e361a3572ef80a1ce3bf8f3a232b2b2378c88dfbc1d3af8bf757",
    ("g1-m03", CHECKOUT + "🔑️private-key/🧪️tests/🟦️.ts"): "b5e330c0fcf27704181753dfd46969799a36f3ef7362efce2c85586b1fedb790",
    ("g1-m03", CHECKOUT + "🔑️private-key/🧬️schema/🔣️.json"): "547cf1562b29c6c9760ef3c1fa676e439c936d35be9a7c6c4e48fdc1e87d5961",
    ("g1-m08", CHECKOUT + "🟦️.ts"): "2730001681e3835ac42c6d826dde8ed9dadf4c61c999835392c9748b84e31c4f",
    ("g1-m08", CHECKOUT + "🧪️tests/🟦️.ts"): "ff900fed6a14f2d23cd6b70e3ab6430aef4112e704873e422c2f691a2cfbfe64",
    ("g1-m08", CHECKOUT + "🧪️tests/🧫️fixtures/🔣️.json"): "8188fd1b89d953380af9d37eb27e925645d95eba0a82c55acc1432b1e009bb9d",
    ("g1-m11", CHECKOUT + "🔒️lock-settle/🟦️.ts"): "80bcacfb63efcf61b88a6608873b829bad15835ab5c4a914e3c80921fd4cfaf8",
    ("g1-m11", CHECKOUT + "🟦️.ts"): "d9b4de17f3017857b3ee69de094f9d394244577266d66312bfe2888190f91b71",
    ("g1-m17", CHECKOUT + "🔒️lock-settle/🟦️.ts"): "d962bb78b028e6d0c551f2daa2a80c5a13f3606081f01f300c5b91de875fd643",
    ("g1-m20", CHECKOUT + "🧪️tests/🟦️.ts"): "b5d45361d7fda23862d1b9a51d770c3499e2b6779fa8af620ab4c3f859247137",
}
CODE = (".ts", ".tsx", ".mts", ".cts", ".js", ".mjs", ".jsx")
SKIP = {"node_modules", "target", "dist", ".cache", ".git", "🗑️generated", ".🧬semio"}
LIMIT = next((float(a[8:]) * 60 for a in sys.argv if a.startswith("--limit=")), 1200)
SINCE = time.mktime(time.strptime("2026." + next((a[8:] for a in sys.argv if a.startswith("--since=")), "30.12"), "%Y.%d.%m")) * 1000


def digest(data):
    return None if data is None else hashlib.sha256(data).hexdigest()


def on_disk(path):
    try:
        with open(path, "rb") as file:
            return file.read()
    except (FileNotFoundError, NotADirectoryError, IsADirectoryError):
        return None


class Mesh:
    """📡️ The two questions to a machine."""
    def __init__(self):
        spec = importlib.util.spec_from_file_location("mesh_read", HERE + "mesh_read.py")
        self.module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(self.module)
        os.chdir(LIVE)

    def read(self, machine, paths):
        return self.module.read(machine, paths, 180, max(30, len(paths))) if paths else {}

    def listing(self, machine, folders):
        for _ in range(3):
            try:
                done = subprocess.run([self.module.REPO, "fleet", "mesh", "call", machine, "listing", "--json", "--language=en", "--input=" + json.dumps({"dirs": folders}, ensure_ascii=False)], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, timeout=180).stdout.decode("utf8", "replace")
                result = json.loads(done[done.index("{"):])["result"]
                rows = [(unquote(row["dir"]), [(unquote(entry[0]), entry[1], entry[2], entry[3]) for entry in row.get("entries") or []]) for row in result["rows"]]
                return rows, [unquote(rest if isinstance(rest, str) else rest["dir"]) for rest in result.get("rest") or []]
            except Exception:
                continue
        return None


def stage_sum(name):
    script = HERE + "../FAST-LANDINGS-AND-TESTS/stage-sum.py"
    return subprocess.run([sys.executable, "-I", script, name], capture_output=True, text=True).stdout.split(" ")[0]


def end_state(stages):
    """🏁️ Every file the chain writes, as it stands after the last step, and every text it has on the way."""
    end, seen = {}, {}
    for name, _ in stages:
        top = HOME + name + "/tree/"
        for folder, _, files in os.walk(top):
            for file in files:
                path = os.path.relpath(os.path.join(folder, file), top)
                end[path] = on_disk(top + path)
                seen.setdefault(path, set()).add(digest(end[path]))
    return end, seen


def aliases():
    """🏷️ `{specifier: path}` of every package of the workspaces and every path of tsconfig.json."""
    found, patterns = {}, []
    root = json.loads(on_disk(LIVE + "package.json") or "{}")
    for pattern in root.get("workspaces") or []:
        for folder in glob.glob(LIVE + glob.escape(pattern).replace("[*]", "*")):
            manifest = on_disk(folder + "/package.json")
            if manifest is None:
                continue
            manifest, relative = json.loads(manifest), os.path.relpath(folder, LIVE)
            name, exports = manifest.get("name"), manifest.get("exports")
            if not name:
                continue
            if exports is None:
                exports = {".": manifest.get("types") or manifest.get("module") or manifest.get("main") or "index.ts"}
            if isinstance(exports, str) or not any(key.startswith(".") for key in exports):
                exports = {".": exports}
            for key, value in exports.items():
                while isinstance(value, dict):
                    value = next((value[k] for k in ("types", "bun", "import", "default") if k in value), next(iter(value.values()), None))
                if not isinstance(value, str):
                    continue
                specifier, target = name + key[1:], posixpath.normpath(relative + "/" + value)
                if "*" in specifier:
                    patterns.append((specifier, target))
                else:
                    found[specifier] = target
    config = on_disk(LIVE + "tsconfig.json")
    if config:
        options = json.loads(re.sub(r"^\s*//.*$", "", config.decode(), flags=re.M)).get("compilerOptions", {})
        for key, value in options.get("paths", {}).items():
            target = posixpath.normpath(value[0])
            if "*" in key:
                patterns.append((key, target))
            else:
                found.setdefault(key, target)
    return found, patterns


class View:
    """👓️ What a machine holds after the chain: its own files, over the end state, over live."""
    def __init__(self, own, end, names):
        self.own, self.end, (self.names, self.patterns) = own, end, names

    def text(self, path):
        if path in self.end:
            return self.end[path]
        return self.own[path] if path in self.own else on_disk(LIVE + path)

    def resolve(self, importer, specifier):
        if specifier.startswith("."):
            path = posixpath.normpath(posixpath.join(posixpath.dirname(importer), specifier))
        elif specifier in self.names:
            path = self.names[specifier]
        else:
            path = None
            for key, target in self.patterns:
                head, _, tail = key.partition("*")
                if specifier.startswith(head) and specifier.endswith(tail):
                    path = target.replace("*", specifier[len(head):len(specifier) - len(tail)])
                    break
            if path is None:
                return None
        for candidate in (path, path + ".ts", path + ".tsx", path + "/index.ts"):
            if self.text(candidate) is not None:
                return candidate
        return path

    def exports(self, path, seen=()):
        """📤️ `(names, reaches a changed module)` of a module, re-exports followed."""
        data = self.text(path)
        if data is None or path in seen:
            return set(), path in MODULES
        source = re.sub(r"/\*.*?\*/", "", data.decode("utf8", "replace"), flags=re.S)
        names = set(re.findall(r"^\s*export\s+(?:declare\s+)?(?:default\s+)?(?:async\s+)?(?:abstract\s+)?(?:function\*?|class|type|interface|enum|const|let|var|namespace)\s+([A-Za-z_$][\w$]*)", source, re.M))
        reaches = path in MODULES
        for match in re.finditer(r"export\s*(?:type\s*)?\{([^}]*)\}\s*(?:from\s*[\"']([^\"']+)[\"'])?", source):
            names |= {item.split()[-1] for item in match.group(1).split(",") if item.strip()}
            if match.group(2):
                target = self.resolve(path, match.group(2))
                reaches = reaches or bool(target) and self.exports(target, seen + (path,))[1]
        for match in re.finditer(r"export\s*\*\s*(?:as\s+([\w$]+)\s+)?from\s*[\"']([^\"']+)[\"']", source):
            target = self.resolve(path, match.group(2))
            if match.group(1):
                names.add(match.group(1))
            elif target:
                inner, through = self.exports(target, seen + (path,))
                names, reaches = names | inner, reaches or through
        return names, reaches


def imported(source):
    """📥️ `(specifier, names)` of every import and re-export, static or dynamic, namespace members included."""
    listed = lambda text: [re.sub(r"^type\s+", "", item.strip()).split(" as ")[0].split(":")[0].strip() for item in text.split(",") if item.strip() and not item.strip().startswith("...")]
    for match in re.finditer(r"\b(?:import|export)\s+(?:type\s+)?(?:[\w$]+\s*,\s*)?\{([^}]*)\}\s*from\s*[\"']([^\"'\n]+)[\"']", source):
        yield match.group(2), listed(match.group(1))
    for match in re.finditer(r"\{([^{}]*)\}\s*=\s*await\s+import\(\s*[\"']([^\"']+)[\"']", source):
        yield match.group(2), listed(match.group(1))
    for match in re.finditer(r"import\(\s*[\"']([^\"']+)[\"']\s*\)\s*\)?\s*\.\s*(?!then\b)([A-Za-z_$][\w$]*)", source):
        yield match.group(1), [match.group(2)]
    for match in re.finditer(r"import\(\s*[\"']([^\"']+)[\"']\s*\)\s*\.then\(\s*(?:async\s*)?\(\s*\{([^}]*)\}", source):
        yield match.group(1), listed(match.group(2))
    for match in re.finditer(r"(?:import\s+(?:type\s+)?\*\s+as\s+([\w$]+)\s+from|(?:const|let)\s+([\w$]+)\s*=\s*await\s+import\()\s*\(?\s*[\"']([^\"']+)[\"']", source):
        alias = match.group(1) or match.group(2)
        yield match.group(3), sorted(set(re.findall(r"(?<![\w$.])" + re.escape(alias) + r"\.([A-Za-z_$][\w$]*)", source)))


def missing_names(own, end, names):
    view, out = View(own, end, names), []
    for path, data in sorted(own.items()):
        if data is None or not path.endswith(CODE) or path in end:
            continue
        for specifier, wanted in imported(data.decode("utf8", "replace")):
            target = view.resolve(path, specifier)
            if not target or not wanted:
                continue
            exported, reaches = view.exports(target)
            if reaches:
                out += [(path, specifier, name) for name in wanted if name not in exported and name != "default"]
    return out


def walk(transport, machine, roots, root_files):
    """🚶️ The machine's code files that live does not hold the same way; `None` when a question stayed without answer."""
    todo, found, started = list(roots), list(root_files), time.time()
    while todo:
        if time.time() - started > LIMIT:
            return None
        part, todo = todo[:40], todo[40:]
        answer = transport.listing(machine, part)
        if answer is None:
            return None
        rows, rest = answer
        if {folder for folder, _ in rows} | set(rest) < set(part):
            return None
        todo += rest
        for folder, entries in rows:
            for name, kind, size, modified in entries:
                path = folder + "/" + name
                if kind == "d" and name not in SKIP:
                    todo.append(path)
                elif kind == "f" and (name.endswith(CODE) or name == "package.json"):
                    try:
                        here = os.stat(LIVE + path).st_size
                    except OSError:
                        here = None
                    if here != size or modified >= SINCE:
                        found.append(path)
    return found


class Texts:
    """📨️ The sums a machine holds, what the journals ever carried, and the securing of a text: the parts of own-texts.py."""
    def __init__(self):
        spec = importlib.util.spec_from_file_location("own_texts", HERE + "../FAST-LANDINGS-AND-TESTS/own-texts.py")
        self.module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(self.module)

    def ask(self, machine, paths):
        return self.module.ask(machine[3:], paths)

    def sent(self, sums):
        return self.module.carried(set(sums)) if sums else set()

    def keep(self, machine, path, sum_):
        return self.module.secure(machine, path, sum_)


def check(transport, texts, stages=STAGES, own_texts=OWN, roots=None, sums=stage_sum, texts_only=False):
    """⚖️ Every machine is asked for every file of the chain; a text that is neither live's nor the chain's and that no journal carried is its own, and only the listed ones may exist."""
    different, silent = [], []
    different += [f"stage {name} is {sums(name)[:16] or 'absent'}, listed {short}" for name, short in stages if not sums(name).startswith(short)]
    end, seen = end_state(stages)
    for (machine, path), sha in own_texts.items():
        stored = HOME + "own-texts-secured/" + machine + "/" + sha
        if digest(on_disk(stored)) != sha or (on_disk(stored + ".path") or b"").decode().strip() != path:
            different.append(f"not secured: {machine} {sha[:12]} {path[-70:]}")
    mine = {path: seen[path] | {digest(on_disk(LIVE + path))} for path in end}
    paths = sorted(set(end) | {path for _, path in own_texts})
    with ThreadPoolExecutor(len(MACHINES)) as pool:
        answers = dict(zip(MACHINES, pool.map(lambda machine: texts.ask(machine, paths), MACHINES)))
    found_own = []
    for machine, rows in answers.items():
        if rows is None:
            silent.append(f"{machine}: no answer")
            continue
        for path in paths:
            there, listed = rows.get(path, "not asked"), own_texts.get((machine, path))
            if there is not None and len(there) != 64:
                silent.append(f"{machine} {path[-70:]}: {there}")
            elif listed:
                if there != listed:
                    different.append(f"{machine} {path[-70:]}: listed {listed[:12]}, there {(there or 'absent')[:12]}")
            elif there and there not in mine.get(path, ()):
                found_own.append((machine, path, there))
    carried = texts.sent([sha for _, _, sha in found_own])
    for machine, path, sha in found_own:
        if sha not in carried:
            different.append(f"{machine} {path[-70:]}: a text of its own that nobody joined, {sha[:12]}, {'secured' if texts.keep(machine, path, sha) else 'NOT SECURED'}")
    print(f"{time.strftime('%T')} {len(paths)} files asked of {len(MACHINES)} machines, {sum(rows is not None for rows in answers.values())} answered", flush=True)
    if not texts_only:
        names = aliases()
        if roots is None:
            manifest = json.loads(on_disk(LIVE + "package.json"))
            roots = sorted({pattern.split("/")[0] for pattern in manifest.get("workspaces") or [] if "/" in pattern} - SKIP)
        root_files = [name for name in os.listdir(LIVE or ".") if name.endswith(CODE)]
        for machine in WALKED:
            found = walk(transport, machine, roots, root_files)
            files = None if found is None else transport.read(machine, found)
            if files is None:
                silent.append(f"{machine}: the walk of its files did not finish")
                continue
            own = {}
            for path, row in files.items():
                if row.get("sha256") and row["sha256"] != digest(on_disk(LIVE + path)):
                    if "base64" not in row:
                        silent.append(f"{machine}: no text for {path[-70:]}")
                        continue
                    own[path] = base64.b64decode(row["base64"])
            lacking = missing_names(own, end, names)
            different += [f"{machine} {path[-70:]} imports {name} from {specifier[-50:]}, not in the end state" for path, specifier, name in lacking]
            print(f"{time.strftime('%T')} {machine}: {len(found)} files asked, {len(own)} differ from live, {len(lacking)} names lack", flush=True)
    for line in different:
        print("DIFFERS", line)
    for line in silent:
        print("SILENT", line)
    print("exit", 1 if different else 4 if silent else 0, "|", len(different), "differences,", len(silent), "silent")
    return 1 if different else 4 if silent else 0


def self_test():
    """🧪️ A pretended world of two machines in a temporary folder: each exit code, an own text nobody listed on a machine nobody named, and an alias with a re-export."""
    global LIVE, HOME, MODULES, MACHINES, WALKED, SINCE
    with tempfile.TemporaryDirectory() as folder:
        LIVE, HOME, MACHINES, WALKED, SINCE = folder + "/live/", folder + "/home/", ["a", "z"], ["a"], 0
        module, barrel, user = "m/core.ts", "p/index.ts", "u/user.ts"
        MODULES = [module]
        def put(path, text):
            os.makedirs(os.path.dirname(path), exist_ok=True)
            open(path, "w").write(text)
        put(LIVE + "package.json", json.dumps({"workspaces": ["p/*", "p"]}))
        put(LIVE + "p/package.json", json.dumps({"name": "@x/p", "exports": {".": "./index.ts"}}))
        put(LIVE + barrel, 'export * from "../m/core.ts";\n')
        put(LIVE + module, "export const one=1;\n")
        put(HOME + "s/tree/" + module, "export const one=1;\nexport const two=2;\n")
        kept = b"export const one=1;\nexport const mine=1;\n"
        put(HOME + "own-texts-secured/a/" + digest(kept), kept.decode())
        put(HOME + "own-texts-secured/a/" + digest(kept) + ".path", module + "\n")
        def world(files, other=None, silent=False, old=()):
            class Fake:
                def read(self, machine, paths):
                    return {p: {"path": p, "sha256": digest(files[p]), "base64": base64.b64encode(files[p]).decode()} if p in files else {"path": p} for p in paths}
                def listing(self, machine, folders):
                    return [(top, [(p.split("/")[-1], "f", len(t), 1) for p, t in files.items() if posixpath.dirname(p) == top]) for top in folders], []
                def ask(self, machine, paths):
                    held = files if machine == "a" else (other or {})
                    return None if silent and machine == "z" else {p: digest(held[p]) if p in held else None for p in paths}
                def sent(self, sums):
                    return {digest(text) for text in old} & set(sums)
                def keep(self, machine, path, sum_):
                    return True
            fake = Fake()
            return fake, fake
        arguments = dict(stages=[("s", "ab")], own_texts={("a", module): digest(kept)}, roots=["m", "u", "p"], sums=lambda name: "abcd")
        fine = {module: kept, user: b'import {two} from "@x/p";\n'}
        stray = {module: b"export const stray=1;\n"}
        assert check(*world(fine), **arguments) == 0
        assert check(*world(fine), **arguments, texts_only=True) == 0
        assert check(*world(fine, other=stray), **arguments, texts_only=True) == 1
        assert check(*world(fine, other=stray, old=stray.values()), **arguments, texts_only=True) == 0
        assert check(*world({**fine, module: kept + b"//\n"}), **arguments) == 1
        assert check(*world({**fine, user: b'import {three} from "@x/p";\n'}), **arguments) == 1
        assert check(*world({**fine, user: b'const {three}=await import("../m/core.ts");\n'}), **arguments) == 1
        assert check(*world({**fine, user: b'import * as all from "../p/index.ts";all.three;\n'}), **arguments) == 1
        assert check(*world(fine, silent=True), **arguments) == 4
    print("self-test passes")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        self_test()
        sys.exit(0)
    listed = next((a[7:] for a in sys.argv if a.startswith("--list=")), None)
    own_texts = {(machine, path): sha for machine, path, sha in json.loads(on_disk(listed))} if listed else OWN
    sys.exit(check(Mesh(), Texts(), own_texts=own_texts, texts_only="--texts-only" in sys.argv))
