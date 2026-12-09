#!/usr/bin/env python3
"""🧭️ Independent oracle of the scope and up-to-date vectors of the native generated-source preparation: closures from the authored crate table, digests from hashlib.
Usage: cargo-generated-sources-scope-oracle.py <output.json>"""
import hashlib, json, os, sys

TAXONOMY = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json"
crates = {
    "crates/app": {"name": "app", "deps": {"lib": "../lib", "shared": {"workspace": True}}, "dev": {"devonly": "../../vendor/devonly"}, "build": {"builder": "../../vendor/builder"}},
    "crates/lib": {"name": "lib"},
    "crates/shared": {"name": "shared"},
    "crates/solo": {"name": "solo"},
    "vendor/devonly": {"name": "devonly"},
    "vendor/builder": {"name": "builder"},
}
consumers = {"tokens": "crates/lib", "shared-gen": "crates/shared", "dev-gen": "vendor/devonly", "build-gen": "vendor/builder", "solo-gen": "crates/solo"}
files = {"Cargo.toml": '[workspace]\nmembers = ["crates/*"]\n[workspace.dependencies]\nshared = { path = "crates/shared" }\n'}
for path, row in crates.items():
    text = f'[package]\nname = "{row["name"]}"\nversion = "0.1.0"\n'
    for table, key in (("dependencies", "deps"), ("dev-dependencies", "dev"), ("build-dependencies", "build")):
        if key in row:
            text += f"[{table}]\n" + "".join(f"{name} = {{ workspace = true }}\n" if isinstance(target, dict) else f'{name} = {{ path = "{target}" }}\n' for name, target in row[key].items())
    files[f"{path}/Cargo.toml"] = text
contracts = {}
for index, (identifier, consumer) in enumerate(consumers.items()):
    owner = f"own/{index}"
    contracts[identifier] = {"ownership": "owned", "ownerPath": owner, "target": f"p{index}:generate", "nativeConsumers": [consumer]}
    files[f"{owner}/📋️project.json"] = json.dumps({"name": f"p{index}", "targets": {"generate": {"executor": "repo:script", "options": {"cwd": owner, "command": f"repo ./📜️script.ts --id={index}"}}}}, ensure_ascii=False)
    files[f"{owner}/📜️script.ts"] = ""
files[TAXONOMY] = json.dumps({"generatorContracts": contracts}, ensure_ascii=False)

by_name = {row["name"]: path for path, row in crates.items()}
shared = {"shared": "crates/shared"}

def closure(roots, tests):
    seen, stack = set(), list(roots)
    while stack:
        path = stack.pop()
        if path in seen:
            continue
        seen.add(path)
        for key in ("deps", "build") + (("dev",) if tests else ()):
            for name, spec in crates[path].get(key, {}).items():
                stack.append(shared[name] if isinstance(spec, dict) else os.path.normpath(os.path.join(path, spec)).replace("\\", "/"))
    return seen

def expected(words):
    head = words[: words.index("--")] if "--" in words else words
    names, i = [], 0
    while i < len(head):
        word = head[i]
        if word in ("-p", "--package"):
            i += 1
            names.append(head[i].split("@")[0])
        elif word.startswith("--package="):
            names.append(word[len("--package="):])
        elif word.startswith("-p") and len(word) > 2:
            names.append(word[2:])
        i += 1
    verb = next((word for word in head if not word.startswith(("-", "+"))), None)
    tests = verb in ("test", "bench", "t") or any(word.split("=")[0] in ("--tests", "--all-targets", "--benches", "--examples", "--test", "--bench", "--example") or word == "--profile=test" for word in head)
    scope = {"workspace": True} if not names or any(word in ("--workspace", "--all") for word in head) else {"packages": sorted(set(names)), "tests": tests}
    reach = set(crates) if "workspace" in scope or any(name not in by_name for name in names) else closure([by_name[name] for name in names], tests)
    return scope, sorted(identifier for identifier, consumer in consumers.items() if consumer in reach)

rows = []
for words in (["check", "-p", "solo"], ["check", "-p", "lib"], ["check", "-p", "app"], ["test", "-p", "app"], ["check", "-p", "app", "--all-targets"], ["check", "--workspace"], ["check"], ["check", "-p", "app", "--workspace"], ["check", "--all", "-p", "lib"], ["check", "-p", "unknown"], ["check", "-p", "lib", "-p", "solo"], ["build", "--package=shared"], ["build", "-pshared"], ["build", "-p", "shared@0.1.0"], ["check", "-p", "lib", "--", "-p", "app"], ["build", "-p", "app", "--profile=test"], ["+nightly", "bench", "-p", "lib"], ["check", "-p", "devonly"], ["check", "-p", "builder", "-p", "shared"]):
    scope, ids = expected(words)
    rows.append({"words": words, "scope": scope, "ids": ids})

digest_tree = {"in/a.txt": "alpha\n", "in/sub/b.txt": "beta\n", "in/node_modules/c.txt": "skipped\n", "out/x": "written\n", "out/y/z": "deep\n"}
sha = lambda text: hashlib.sha256(text.encode()).hexdigest()
def digest(salt, entries):
    return sha(salt + "\n" + "".join(f"{path}\t{content}\n" for path, content in entries))
salt = "p0:generate\t./📜️script.ts --id=0"
inputs = [("in/a.txt", sha(digest_tree["in/a.txt"])), ("in/sub/b.txt", sha(digest_tree["in/sub/b.txt"])), ("missing.txt", "-")]
outputs = [("out/x", sha(digest_tree["out/x"])), ("out/y/z", sha(digest_tree["out/y/z"]))]

import re
def specs(text):
    return [m.group(2) for m in re.finditer(r"""(?<![\w$.])(?:from|import|require)\s*\(?\s*(["'])([^"'\n]+)\1""", text)]

import_tree = {
    "own/0/📜️script.ts": 'import {a} from "./lib/a.ts";\nimport type {T} from "../shared/types";\nexport * from "./re.js";\nimport data from "./data.json" with {type:"json"};\nconst m = await import("./dyn.mjs");\nimport {multi,\n  line} from\n  "./lib";\nimport fs from "node:fs";\nimport ajv from "ajv";\nimport {ws} from "@acme/ws-lib";\nimport {sub} from "@acme/ws-lib/sub";\nimport "./missing.ts";\nconst u = import.meta.url;\n// import "./commented.ts";\n',
    "own/0/lib/a.ts": 'import "../📜️script.ts";\nexport const a = 1;\n',
    "own/0/lib/index.ts": 'export const multi = 1;\n',
    "own/0/re.ts": 'import {deep} from "./deep/d";\n',
    "own/0/deep/d.ts": 'export const deep = 1;\n',
    "own/0/data.json": '{"k":1}',
    "own/0/dyn.mjs": 'export default 1;\n',
    "own/0/commented.ts": 'export {};\n',
    "own/0/unrelated.ts": 'export {};\n',
    "own/shared/types.ts": 'export type T = 1;\n',
    "package.json": '{"workspaces":["packages/*"],"dependencies":{"ajv":"^8.0.0"},"devDependencies":{"unrelated":"2.0.0"}}',
    "bun.lock": '{\n  "lockfileVersion": 1,\n  "packages": {\n    "ajv": ["ajv@8.17.1", "", { "dependencies": { "fast-deep-equal": "^3.1.3" } }, "sha512-AAA"],\n    "unrelated": ["unrelated@2.0.0", "", {}, "sha512-CCC"],\n  }\n}\n',
    "packages/ws-lib/package.json": '{"name":"@acme/ws-lib","main":"src/main.ts"}',
    "packages/ws-lib/src/main.ts": 'import "./helper";\n',
    "packages/ws-lib/src/helper.ts": 'export {};\n',
    "packages/ws-lib/sub.ts": 'export const sub = 1;\n',
    "packages/other/package.json": '{"name":"@acme/other"}',
    "packages/other/index.ts": 'export {};\n',
}
exts = [".ts", ".mjs", ".js", ".tsx", ".json", ".mts", ".cjs", ".cts"]
def resolve_file(base):
    options = [base] + [base + e for e in exts]
    if base.endswith(".js"): options.insert(1, base[:-3] + ".ts")
    options += [os.path.join(base, "index" + e) for e in exts]
    return next((o for o in options if o in import_tree), None)
externals = set()
def closure(script):
    seen, stack = set(), [script]
    while stack:
        f = stack.pop()
        if f in seen or f not in import_tree: continue
        seen.add(f)
        if not f.endswith((".ts", ".mjs", ".js", ".tsx", ".mts", ".cjs", ".cts")): continue
        for sp in specs(import_tree[f]):
            if sp.startswith("."):
                t = resolve_file(os.path.normpath(os.path.join(os.path.dirname(f), sp)))
                if t: stack.append(t)
            elif sp.startswith(("node:", "bun:")): pass
            elif sp == "@acme/ws-lib" or sp.startswith("@acme/ws-lib/"):
                seen.add("packages/ws-lib/package.json")
                t = resolve_file(os.path.normpath("packages/ws-lib/" + (sp[len("@acme/ws-lib/"):] if "/" in sp[len("@acme/"):] else "src/main.ts")))
                if t: stack.append(t)
            else: externals.add("/".join(sp.split("/")[:2 if sp.startswith("@") else 1]))
    return sorted(seen)
imported = closure("own/0/📜️script.ts")
def external_rows(name):
    manifest = json.loads(import_tree["package.json"])
    line = next((f"{sec}\t{name}\t{manifest[sec][name]}" for sec in ("dependencies", "devDependencies", "optionalDependencies", "peerDependencies") if name in manifest.get(sec, {})), None)
    lock = next((l.strip() for l in import_tree["bun.lock"].splitlines() if l.strip().startswith(f'"{name}": [')), None)
    entry = None
    if lock:
        strings = lock[lock.index("[") :].split('"')[1::2]
        entry = f"{name}\t{strings[0]}\t" + next((t for t in reversed(strings) if t.startswith("sha")), "-")
    return [(f"package.json#{name}", "-" if line is None else sha(line)), (f"bun.lock#{name}", "-" if entry is None else sha(entry))]
def entry(path):
    return sha(import_tree[path])
imports = {"files": import_tree, "producer": {"id": "p0", "target": "p0:generate", "cwd": "own/0", "owner": "own/0", "args": ["./📜️script.ts", "--id=0"]}, "patterns": ["own/0/data.json"], "imported": imported, "inputs": None}
all_inputs = sorted(set(imported) | {"own/0/data.json"})
import_rows = [(path, sha(import_tree[path])) for path in all_inputs] + [row for name in sorted(externals) for row in external_rows(name)]
imports["externals"] = sorted(externals)
imports["inputs"] = digest(salt, sorted(import_rows))
imports["imported"] = imported

cons_tree = {
    "crates/a/Cargo.toml": '[package]\nname = "a"\nversion = "0.1.0"\n',
    "crates/a/src/lib.rs": 'mod inner;\n#[path = "../../../gen/tokens.rs"]\npub mod tokens;\nconst J: &str = include_str!("../../../gen/data.json");\nconst F: &str = include_str!("../../../foreign/f.txt");\n',
    "crates/a/src/inner.rs": 'pub mod deep;\n',
    "crates/a/src/inner/deep.rs": 'const B: &[u8] = include_bytes!("../../../../gen/bin.dat");\n',
    "crates/b/Cargo.toml": '[package]\nname = "b"\nversion = "0.1.0"\n',
    "crates/b/src/lib.rs": '// include_str!("../../../gen/commented.txt")\n#[path = "../../../gen/absent.rs"]\nmod absent;\n',
    "crates/c/Cargo.toml": '[package]\nname = "c"\nversion = "0.1.0"\n[lib]\npath = "lib/main_lib.rs"\n',
    "crates/c/lib/main_lib.rs": 'const L: &str = include_str!("../local.txt");\nconst T: &str = include_str!("../../../tracked/t.txt");\n',
    "crates/d/Cargo.toml": '[package]\nname = "d"\nversion = "0.1.0"\n',
    "crates/d/build.rs": 'include!(concat!(env!("OUT_DIR"), "/x.rs"));\nfn main(){}\n',
    "crates/d/src/main.rs": 'include!("../../../gen/tokens.rs");\n',
    "crates/d/tests/t.rs": 'mod helper;\n',
    "crates/d/tests/helper.rs": 'const Z: &str = include_str!("../../../gen/sub/z.txt");\n',
}
contracts_c = {
    "gen1": {"ownership": "owned", "nativeConsumers": ["crates/a"], "outputRoots": [{"path": "gen", "inclusion": "ignored"}]},
    "kept": {"ownership": "owned", "outputRoots": [{"path": "tracked", "inclusion": "tracked"}]},
    "other": {"ownership": "foreign", "outputRoots": [{"path": "foreign", "inclusion": "ignored"}]},
}
expected_c = [
    {"directory": "crates/b", "id": "gen1", "file": "gen/absent.rs"},
    {"directory": "crates/d", "id": "gen1", "file": "gen/sub/z.txt"},
    {"directory": "crates/d", "id": "gen1", "file": "gen/tokens.rs"},
]
consumers = {"files": cons_tree, "contracts": contracts_c, "directories": ["crates/a", "crates/b", "crates/c", "crates/d"], "undeclared": sorted(expected_c, key=lambda r: (r["directory"], r["id"], r["file"]))}
json.dump({"version": 1, "tree": files, "scopes": rows, "digest": {"patterns": ["in/**/*.txt", "missing.txt"], "roots": ["out"], "salt": salt, "files": digest_tree, "inputs": digest(salt, sorted(inputs)), "outputs": digest(salt, sorted(outputs))}, "imports": imports, "consumers": consumers}, open(sys.argv[1], "w", encoding="utf8"), ensure_ascii=False, indent=1)
