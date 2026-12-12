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
    seen, current = {}, None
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
    answers = []
    for part in parts:
        states = [seen.get((part["package"], part["binary"]), {}).get(f) for f in part["filters"]]
        answers.append("failed" if "FAILED" in states else "split" if None in states else "ok")
    return answers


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
        "verdicts": [verdicts(row["output"], row["parts"], row.get("owners", {})) for row in vectors["verdicts"]],
    }, ensure_ascii=False))
