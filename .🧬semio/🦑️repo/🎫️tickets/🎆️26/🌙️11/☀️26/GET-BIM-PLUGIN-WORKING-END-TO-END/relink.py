"""🔗️ Runs the recorded linker call of a kept lane again, with replaced archives.
usage: python3 -I relink.py KEPT_DIR OUTPUT [--check] [crate_name=path.rlib ...]; KEPT_DIR is the unpacked bim-lane-NAME.tar.gz (relink-one-crate.md)."""
import glob, json, os, re, subprocess, sys

kept, output = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2])
check = "--check" in sys.argv[3:]
replaced = dict(item.split("=", 1) for item in sys.argv[3:] if "=" in item)
facts = json.load(open(kept + "/facts.json", encoding="utf-8"))
calls = [(path, json.load(open(path, encoding="utf-8", errors="surrogateescape"))) for path in glob.glob(kept + "/calls/*/call.json")]
linkers = sorted((row for row in calls if os.path.basename(row[1]["argv"][0]) == "wasm-component-ld"), key=lambda row: os.path.getmtime(row[0]))
if not linkers:
    sys.exit("no recorded wasm-component-ld call in " + kept)
path, call = linkers[-1]
lanes = {lane: kept + "/lane/" + os.path.basename(lane) for lane in facts["lanes"]}
taken, missing, arguments = set(), [], []
for item in call["expanded"][1:]:
    if item in call["loose"]:
        item = os.path.dirname(path) + "/loose/" + call["loose"][item]
    for old, new in lanes.items():
        item = item.replace(old, new)
    found = re.search(r"/lib([a-z0-9_]+)-[0-9a-f]+\.rlib$", item)
    if found and found[1] in replaced:
        taken.add(found[1])
        item = os.path.abspath(replaced[found[1]])
    if item.startswith("/") and item.endswith((".o", ".rlib", ".a")) and not os.path.isfile(item) and (not arguments or arguments[-1] != "-o"):
        missing.append(item)
    arguments.append(item)
arguments[arguments.index("-o") + 1] = output
unused = set(replaced) - taken
print(len(arguments), "arguments, replaced", sorted(taken), "not in the call", sorted(unused), "missing", len(missing), missing[:3])
if missing or unused or check:
    sys.exit(bool(missing or unused))
response = output + ".rsp"
open(response, "w", encoding="utf-8", errors="surrogateescape").write("\n".join(arguments))
tools = os.path.dirname(call["argv"][0])
environment = dict(os.environ, PATH=tools + "/gcc-ld:" + tools + ":/usr/bin:/bin")
sys.exit(subprocess.run([call["argv"][0], "@" + response], env=environment).returncode)
