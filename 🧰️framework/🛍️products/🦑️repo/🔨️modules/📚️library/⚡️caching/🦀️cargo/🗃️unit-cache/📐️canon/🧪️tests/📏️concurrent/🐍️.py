"""🐍️ Independent Python count of the distinct units of concurrent Cargo requests: reads {units: [{cls, cwd, workspace, args}]} on stdin (the command lines the wrapper holds after Cargo's frame, before the canonical request shape) and writes {before, after}: the number of distinct compilations per class (crate and crate types) summed over classes, as is and with the canonical request shape applied by the Python model of the canon rules. Two compilations are equal when their command lines are equal without what never reaches the key: the output directory, the incremental directory, the crate metadata and file-name suffix, the dependency search path, the dependency paths and the remaps of the build directory and the compiler source."""
import json
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import importlib.util

spec = importlib.util.spec_from_file_location("canon_oracle", os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "🐍️oracle", "🐍️.py"))
canon = importlib.util.module_from_spec(spec)
spec.loader.exec_module(canon)


def neutral(args):
    out, i = [], 0
    while i < len(args):
        a = args[i]
        nxt = args[i + 1] if i + 1 < len(args) else ""
        if a == "--out-dir" or a == "--diagnostic-width" or a == "--error-format" or a == "--json":
            i += 2
            continue
        if a.startswith(("--out-dir=", "--error-format=", "--json=")):
            i += 1
            continue
        if a == "-C" and nxt.startswith(("incremental=", "metadata=", "extra-filename=")):
            i += 2
            continue
        if a == "-L" and nxt.startswith("dependency="):
            i += 2
            continue
        if a == "--extern":
            out += ["--extern", nxt.split("=")[0]]
            i += 2
            continue
        if a.startswith("--remap-path-prefix="):
            to = a.rsplit("=", 1)[1]
            if to == "/cargo/build-dir" or to.startswith("/rustc/"):
                i += 1
                continue
        out.append(a)
        i += 1
    return tuple(out)


def count(units, apply):
    classes = {}
    for unit in units:
        args = canon.run({"args": unit["args"], "cwd": unit["cwd"], "workspace": unit["workspace"]})["args"] if apply else unit["args"]
        classes.setdefault(unit["cls"], set()).add(neutral(args))
    return sum(len(v) for v in classes.values())


if __name__ == "__main__":
    request = json.load(sys.stdin)
    json.dump({"before": count(request["units"], False), "after": count(request["units"], True)}, sys.stdout)
