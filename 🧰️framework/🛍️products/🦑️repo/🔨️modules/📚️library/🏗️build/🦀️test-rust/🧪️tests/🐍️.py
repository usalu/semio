#!/usr/bin/env python3
"""🐍️ Independent oracle of `repo test-rust`. It shares no code with `../🟦️.ts`: it reads only the command prefix of the policy, resolves test paths, builds the merged Cargo command line and judges every part from libtest output with its own parser, and prints the answers to the vectors.
usage: 🐍️.py <vectors.json>     print {"selections": [...], "arguments": [...], "verdicts": [...]}
Python 3.9 compatible."""
import json, os, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
POLICY = json.load(open(os.path.join(HERE, "..", "🔣️.json"), encoding="utf8"))


def norm(name):
    return name.replace("-", "_")


def select(path, packages):
    parts = path.split("::")
    owner = next((p for p in sorted(packages) if norm(p) == norm(parts[0])), None)
    if owner is None:
        return {"error": "unknownCrate"}
    if len(parts) < 2 or any(s == "" for s in parts[1:]):
        return {"error": "noFilter"}
    test = None
    if len(parts) > 2:
        test = next((t for t in packages[owner] if norm(t) == norm(parts[1])), None)
    rest = parts[2:] if test is not None else parts[1:]
    target = {"kind": "lib"} if test is None else {"kind": "test", "name": test}
    return {"expected": {"path": path, "package": owner, "binary": norm(owner) if test is None else norm(test), "target": target, "filter": "::".join(rest)}}


def arguments(target, parts):
    cargo = POLICY["cargo"]
    packages, filters = [], []
    for part in parts:
        if part["package"] not in packages:
            packages.append(part["package"])
        for f in part["filters"]:
            if f not in filters:
                filters.append(f)
    head = cargo["prefix"] + [cargo["verb"]]
    for p in packages:
        head += ["-p", p]
    head += ["--lib"] if target["kind"] == "lib" else ["--test", target["name"]]
    collides = any(len({p["package"] for p in parts if p["binary"] == part["binary"]}) > 1 for part in parts)
    return head + cargo["always"] + ([cargo["artifactFormat"]] if collides else []) + ["--"] + filters + [cargo["exact"]]


def workspaces(crates, known, paths):
    found = set()
    for path in paths:
        name = norm(path.split("::")[0])
        if any(row["lib"] == name or norm(row["package"]) == name for row in known):
            continue
        found.update(row["workspace"] for row in crates if norm(row["name"]) == name and row["workspace"] != POLICY["rootManifest"])
    return sorted(found)


def binary_of(line):
    text = line.strip()
    if not text.startswith("Running ") or not text.endswith(")") or "(" not in text:
        return None
    inside = text[text.rindex("(") + 1:-1].replace("\\", "/").split("/")[-1]
    if inside.lower().endswith(".exe"):
        inside = inside[:-4]
    name, _, digest = inside.rpartition("-")
    if not name or not digest or any(c not in "0123456789abcdef" for c in digest.lower()):
        return None
    return norm(name), inside


def verdicts(output, parts, owners):
    seen, current, ran = {}, None, set()
    artifacts = {}
    for line in output:
        if line.startswith("{"):
            frame = json.loads(line)
            if frame.get("reason") == "compiler-artifact" and frame.get("profile", {}).get("test") and frame.get("executable"):
                stem = frame["executable"].replace(chr(92), "/").split("/")[-1].removesuffix(".exe")
                artifacts[stem] = owners.get(frame["package_id"])
            continue
        b = binary_of(line)
        if b is not None:
            binary, stem = b
            candidates = {p["package"] for p in parts if p["binary"] == binary}
            current = (next(iter(candidates)) if len(candidates) == 1 else artifacts.get(stem), binary)
            if current[0] is not None:
                ran.add(current)
            continue
        if line.strip().startswith("Doc-tests "):
            current = None
            continue
        if current is None or not line.startswith("test ") or " ... " not in line:
            continue
        name, _, state = line[5:].partition(" ... ")
        state = state.split(",")[0].strip()
        if state in ("ok", "FAILED", "ignored"):
            results = seen.setdefault(current, {})
            if results.get(name) != "FAILED":
                results[name] = state
    answers, unmatched = [], []
    for part in parts:
        states = [seen.get((part["package"], part["binary"]), {}).get(f) for f in part["filters"]]
        answers.append("failed" if "FAILED" in states else "split" if None in states else "ok")
        key = (part["package"], part["binary"])
        unmatched.append([f for f, st in zip(part["filters"], states) if st is None] if key in ran else [])
    return answers, unmatched


def resolve(query, packages, listing):
    tests, owners = [], []
    for line in listing:
        b = binary_of(line)
        if b is not None:
            owners = [(p["package"], None) for p in packages if norm(p["lib"]) == b[0]] + [(p["package"], t) for p in packages for t in p["tests"] if norm(t) == b[0]]
            continue
        if line.strip().startswith("Doc-tests "):
            owners = []
            continue
        if line.endswith(": test") and not line[0].isspace():
            tests += [(o[0], o[1], line[:-6]) for o in owners]

    def full(t):
        lib = next(p["lib"] for p in packages if p["package"] == t[0])
        return lib + "::" + t[2] if t[1] is None else lib + "::" + norm(t[1]) + "::" + t[2]
    if "/" in query or "\\" in query or query.endswith(".rs"):
        path = query.replace("\\", "/")
        owner = max((p for p in packages if path == p["directory"] or path.startswith(p["directory"] + "/")), key=lambda p: len(p["directory"]), default=None)
        if owner is None:
            return {"error": "noMatch"}
        if path == owner["directory"]:
            paths = sorted({full(t) for t in tests if t[0] == owner["package"]})
            return {"expected": paths} if paths else {"error": "noMatch"}
        inside = path[len(owner["directory"]) + 1:].split("/")
        found = []
        if inside[0] == "src" and len(inside) > 1:
            mods = [m[:-3] if m.endswith(".rs") else m for m in inside[1:]]
            if mods[-1] in ("lib", "main", "mod"):
                mods.pop()
            prefix = "::".join(mods)
            found = [t for t in tests if t[0] == owner["package"] and t[1] is None and (prefix == "" or t[2].startswith(prefix + "::"))]
        elif inside[0] == "tests" and len(inside) > 1:
            target = inside[1][:-3] if inside[1].endswith(".rs") else inside[1]
            found = [t for t in tests if t[0] == owner["package"] and t[1] is not None and norm(t[1]) == norm(target)]
        paths = sorted({full(t) for t in found})
        return {"expected": paths} if paths else {"error": "noMatch"}
    if "::" in query and any(norm(p["lib"]) == norm(query.split("::")[0]) or norm(p["package"]) == norm(query.split("::")[0]) for p in packages):
        return {"expected": [query]}
    paths = sorted({full(t) for t in tests if t[2] == query or t[2].endswith("::" + query)})
    if not paths:
        crate = next((p for p in packages if norm(p["lib"]) == norm(query) or norm(p["package"]) == norm(query)), None)
        every = sorted({full(t) for t in tests if crate is not None and t[0] == crate["package"]})
        return {"expected": every} if every else {"error": "noMatch"}
    return {"error": "ambiguous"} if len(paths) > 1 else {"expected": paths}


def package_name(text):
    inside = False
    for line in text.splitlines():
        line = line.strip()
        if line.startswith("["):
            inside = line == "[package]"
        elif inside:
            m = re.match(r'name\s*=\s*"([^"]+)"', line)
            if m:
                return m.group(1)
    return None


def has_workspace(text):
    return any(re.match(r"\[workspace[\].]", line) for line in text.splitlines())


def workspace_list(text, key):
    inside, listing, entries = False, False, []
    for line in text.splitlines():
        t = line.strip()
        if t.startswith("["):
            inside, listing = t == "[workspace]", False
        elif inside and re.match(key + r"\s*=\s*\[", t):
            listing = True
            entries += re.findall(r'"([^"]+)"', t)
            if "]" in t.split("[", 1)[1]:
                listing = False
        elif inside and listing:
            entries += re.findall(r'"([^"]+)"', t)
            if t.startswith("]"):
                listing = False
    return entries


def declared(root, manifests):
    rows = {}
    declared_entries = [entry.rstrip("/") for entry in workspace_list(root, "exclude") if "*" not in entry]
    folders = [d for entry in declared_entries for d in ([entry] if entry in manifests else sorted(path for path in manifests if path.startswith(entry + "/") and "/" not in path[len(entry) + 1:]))]
    for d in folders:
        if d not in manifests:
            continue
        members = [package_name(manifests.get(d + "/" + m.rstrip("/"), "")) for m in workspace_list(manifests[d], "members") if "*" not in m]
        for name in [package_name(manifests[d])] + members:
            if name and name not in rows:
                rows[name] = d + "/Cargo.toml"
    return [{"name": name, "workspace": rows[name]} for name in sorted(rows)]


def file_workspace(file, manifests, crates):
    parts = file.replace("\\", "/").split("/")[:-1]
    chain = ["/".join(parts[:len(parts) - i]) for i in range(len(parts))] + [""]
    crate = next((d for d in chain if package_name(manifests.get(d, ""))), None)
    if crate is None:
        return "Cargo.toml"
    name = package_name(manifests[crate])
    standalone = next((c for c in crates if c["name"] == name), None)
    if standalone:
        return standalone["workspace"]
    owner = next((d for d in chain[chain.index(crate):] if has_workspace(manifests.get(d, ""))), None)
    return "Cargo.toml" if owner in (None, "") else owner + "/Cargo.toml"


def merge_environment(env):
    names = env["SEMIO_CARGO_RUNTIME_INPUTS"].split(",") if "SEMIO_CARGO_RUNTIME_INPUTS" in env else []
    if len(names) > 32 or len(set(names)) != len(names):
        return None
    if any(not re.fullmatch("[A-Z_][A-Z0-9_]{0,127}", name) or name not in env for name in names):
        return None
    fixed = {"RUSTFLAGS", "RUSTDOCFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTC_WRAPPER", "RUSTUP_TOOLCHAIN"}
    return sorted((key, value) for key, value in env.items()
                  if key in names or key in fixed or key.startswith(("CARGO_BUILD_", "CARGO_PROFILE_", "CARGO_TARGET_")))


def may_share(row):
    left, right = merge_environment(row["left"]), merge_environment(row["right"])
    return left is not None and left == right


if __name__ == "__main__":
    vectors = json.load(open(sys.argv[1], encoding="utf8"))
    print(json.dumps({
        "sharing": [may_share(row) for row in json.load(open(os.path.join(HERE, "merge-environment.json"), encoding="utf8"))],
        "selections": [select(row["path"], vectors["packages"]) for row in vectors["selections"]],
        "arguments": [arguments(row["target"], row["parts"]) for row in vectors["arguments"]],
        "workspaces": [workspaces(row["crates"], row["known"], row["paths"]) for row in vectors["workspaces"]],
        "declarations": [declared(row["root"], row["manifests"]) for row in vectors["declarations"]],
        "fileWorkspaces": [file_workspace(row["file"], row["manifests"], declared(row["manifests"].get("", ""), row["manifests"])) for row in vectors["fileWorkspaces"]],
        "resolutions": [resolve(row["query"], row["packages"], row["listing"]) for row in vectors["resolutions"]],
        "verdicts": [verdicts(row["output"], row["parts"], row.get("owners", {}))[0] for row in vectors["verdicts"]],
        "unmatched": [verdicts(row["output"], row["parts"], row.get("owners", {}))[1] for row in vectors["verdicts"]],
    }, ensure_ascii=False))
