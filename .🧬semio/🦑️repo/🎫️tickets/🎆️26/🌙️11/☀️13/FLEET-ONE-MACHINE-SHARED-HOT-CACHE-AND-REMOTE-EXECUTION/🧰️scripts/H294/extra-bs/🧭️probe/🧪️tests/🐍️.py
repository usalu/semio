#!/usr/bin/env python3
"""🐍️ Independent oracle of the probe class of a build script (hermetic none / compiler version / compiler compile / foreign program): reads {"scripts":[...]} from stdin, prints one {name,probe} per script. Stdlib only; mirrors the policy of ../../🧬️schema/🔣️.json in a second language."""
import json, os, re, sys

RUSTC_SPELL = re.compile(r'^(?:rustc|rustc_wrapper|wrapper|rustc_workspace_wrapper|workspace_wrapper|cargo_env_var\s*\(\s*"RUSTC"\s*\)|env\s*::\s*var_os\s*\(\s*"RUSTC"\s*\)\s*\??|rustc\.next\(\)\.unwrap\(\)|[a-z_]*rustc[a-z_]*)$')
VERSION_ARGS = re.compile(r'\.arg\s*\(\s*"(?:--version|-V|-vV|--verbose)"\s*\)|\.args\s*\(\s*&?\[\s*"(?:--version|-vV)"')
COMPILE_ARGS = re.compile(r'--emit|--crate-type|--crate-name|--out-dir|probe\.rs|\.rs"')

def strip(code):
    return "\n".join(l for l in code.split("\n") if not re.match(r"^\s*//", l))

def current(code):
    for reason, pat in CUR_MARKERS:
        if re.search(pat, code): return reason
    if ALL_ENV.search(code): return "reads-all-environment"
    for m in ENV_READ.finditer(code):
        n = m.group(1)
        if n in DECLARED or n.startswith(PREFIX): continue
        return "undeclared-environment:" + n[:40]
    return None

def first_arg(code, i):
    depth = 1; j = i
    while j < len(code) and depth:
        depth += {"(": 1, ")": -1}.get(code[j], 0); j += 1
    return code[i:j-1].strip()

GUARDS = {"freebsd-version": "freebsd", "emcc": "emscripten"}
LIBS = {"version_check": "version", "rustc_version": "version", "autocfg": "compile"}

def probe_of(code, deps, target_os=None):
    spawns = [first_arg(code, m.end()) for m in re.finditer(r'\bCommand\s*::\s*new\s*\(', code)]
    foreign = [s for s in spawns if not RUSTC_SPELL.match(s) and not (GUARDS.get(s.strip('"')) is not None and target_os not in (None, GUARDS[s.strip('"')]))]
    if foreign: return "foreign"
    libs = [LIBS[d] for d in deps if d in LIBS]
    comp = bool(spawns)
    if "compile" in libs or (comp and re.search(r"\bprobe\b|--emit|--crate-type|--out-dir", code)): return "compile"
    return "version" if comp or libs else "none"


def main():
    rows = json.load(sys.stdin)["scripts"]
    deps = lambda r: [d.replace("-", "_") for d in r["dependencies"]]
    print(json.dumps([{"name": r["name"], "probe": probe_of(strip(r["source"]), deps(r), r["environment"].get("CARGO_CFG_TARGET_OS"))} for r in rows]))

main()
