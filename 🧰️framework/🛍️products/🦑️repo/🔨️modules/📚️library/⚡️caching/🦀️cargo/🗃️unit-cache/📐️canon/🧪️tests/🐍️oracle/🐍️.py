"""🐍️ Independent Python model of the canonical request shape: reads {cases: [{args, cwd, workspace}]} on stdin and writes [{args, rules}] per case. It shares nothing with the TypeScript beyond the rules in the schema's description: options are found by a left-to-right scan that treats `-C x`, `-Cx`, `--codegen x` and `--codegen=x` alike."""
import json
import os
import re
import sys

POLICY = {"frame": ".", "unlinked": ("lib", "rlib")}


def codegen(args):
    found, i = [], 0
    while i < len(args):
        a = args[i]
        if a in ("-C", "--codegen"):
            text, span = (args[i + 1] if i + 1 < len(args) else ""), 2
        elif a.startswith("--codegen="):
            text, span = a[len("--codegen="):], 1
        elif a.startswith("-C") and len(a) > 2:
            text, span = a[2:], 1
        else:
            i += 1
            continue
        name, _, value = text.partition("=")
        found.append((i, span, name, value))
        i += span
    return found


def drop(args, rows):
    gone = {i + k for i, span, _, _ in rows for k in range(span)}
    return [a for i, a in enumerate(args) if i not in gone]


def compiles(args):
    return any(a == "--out-dir" or a.startswith("--out-dir=") for a in args)


def crate_types(args):
    types, i = [], 0
    while i < len(args):
        a = args[i]
        if a == "--crate-type":
            v = args[i + 1] if i + 1 < len(args) else ""
            i += 1
        elif a.startswith("--crate-type="):
            v = a[len("--crate-type="):]
        else:
            i += 1
            continue
        types += [t for t in v.split(",") if t]
        i += 1
    return types


def lto(args):
    if not compiles(args):
        return args
    types = crate_types(args)
    if not types or not all(t in POLICY["unlinked"] for t in types):
        return args
    rows = codegen(args)
    if any(r[2] in ("lto", "linker-plugin-lto") for r in rows) or "-O" in args:
        return args
    for i, a in enumerate(args):
        if (a.startswith("-Z") or (i > 0 and args[i - 1] == "-Z")) and re.search("lto", a, re.I):
            return args
    levels = [r[3] for r in rows if r[2] == "opt-level"]
    units = [r[3] for r in rows if r[2] == "codegen-units"]
    if not ((levels[-1] if levels else "0") == "0" or (units and units[-1] == "1")):
        return args
    bitcode = [r for r in rows if r[2] == "embed-bitcode"]
    at = (bitcode or rows or [(len(args),)])[0][0]
    return args[:at] + ["-C", "lto=off"] + args[at:]


def strip(args):
    if not compiles(args):
        return args
    types = crate_types(args)
    rows = [r for r in codegen(args) if r[2] == "strip"]
    if rows and types and all(t in POLICY["unlinked"] for t in types):
        return drop(args, rows)
    return args


def same(a, b):
    ta, tb = a.rstrip("/\\") or a, b.rstrip("/\\") or b
    return ta == tb or os.path.realpath(ta) == os.path.realpath(tb)


def frame(args, cwd, workspace):
    if workspace is None or cwd == "" or not same(cwd, workspace):
        return args
    flag = "--remap-path-prefix"

    def rename(spec):
        cut = spec.rfind("=")
        if cut > 0 and spec[cut + 1:] != POLICY["frame"] and same(spec[:cut], cwd):
            return spec[:cut] + "=" + POLICY["frame"]
        return spec

    out = []
    for i, a in enumerate(args):
        if a.startswith(flag + "="):
            out.append(flag + "=" + rename(a[len(flag) + 1:]))
        elif i > 0 and args[i - 1] == flag:
            out.append(rename(a))
        else:
            out.append(a)
    return out


def source_spelling(args, cwd, workspace):
    if workspace is None or cwd == "" or not compiles(args) or not same(cwd, workspace):
        return args
    sources = [i for i, a in enumerate(args) if a.endswith(".rs") and not a.startswith("-")]
    if not sources or not os.path.isabs(args[sources[0]]):
        return args
    at = sources[0]
    for base, path in ((cwd, args[at]), (os.path.realpath(cwd), os.path.realpath(args[at]))):
        rel = os.path.relpath(path, base)
        if rel != "." and not rel.startswith("..") and not os.path.isabs(rel):
            return args[:at] + [rel.replace(os.sep, "/")] + args[at + 1:]
    return args


def run(case):
    args, cwd, workspace = case["args"], case["cwd"], case.get("workspace")
    rules = []
    if frame(args, cwd, workspace) != args:
        rules.append("frame-name")
    if source_spelling(args, cwd, workspace) != args:
        rules.append("source-spelling")
    if lto(args) != args:
        rules.append("lto-unoptimized")
    if strip(args) != args:
        rules.append("strip-unlinked")
    return {"args": source_spelling(frame(strip(lto(args)), cwd, workspace), cwd, workspace), "rules": rules}


if __name__ == "__main__":
    request = json.load(sys.stdin)
    json.dump([run(case) for case in request["cases"]], sys.stdout)
