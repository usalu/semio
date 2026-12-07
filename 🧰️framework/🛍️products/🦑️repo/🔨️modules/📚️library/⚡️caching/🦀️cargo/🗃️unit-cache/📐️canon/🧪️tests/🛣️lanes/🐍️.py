"""🐍️ Independent Python count of the distinct units of one compile requested from several places: reads {units:[{cls,place,wrapper,lane,root,home,args}],places}, replaces every root, home, lane and wrapper path of a command line by a token with plain string replacement (longest first), drops the output directory and the metadata, and writes {distinct over every place, single over the first place alone}.
@see ../🟦️.ts"""
import json
import sys


def tokens(unit):
    return sorted([(unit["lane"], "<lane>"), (unit["root"], "<root>"), (unit["home"], "<home>")], key=lambda row: -len(row[0]))


def neutral(unit):
    out, args, i = [], unit["args"], 0
    while i < len(args):
        a = args[i]
        nxt = args[i + 1] if i + 1 < len(args) else ""
        if a in ("--out-dir", "--error-format", "--json", "--diagnostic-width"):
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
        if a.startswith("--remap-path-prefix=") and (a.endswith("=/cargo/build-dir") or "=/rustc/" in a):
            i += 1
            continue
        out.append(a)
        i += 1
    text = json.dumps(out)
    for path, token in tokens(unit):
        text = text.replace(path, token)
    return text


def main():
    data = json.load(sys.stdin)
    keys, first = {}, {}
    home = data["units"][0]["place"]
    for unit in data["units"]:
        keys.setdefault(unit["cls"], set()).add(neutral(unit))
        if unit["place"] == home:
            first.setdefault(unit["cls"], set()).add(neutral(unit))
    json.dump({"distinct": sum(len(v) for v in keys.values()), "single": sum(len(v) for v in first.values())}, sys.stdout)


main()
