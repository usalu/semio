"""🎚️ Writes the Cargo --config that reproduces the driver's recorded unit graph (argv 1) into argv 2, or compares a second unit graph (--compare) with it."""
import collections, json, re, sys

def name(unit):
    head, _, tail = unit["pkg_id"].rpartition("#")
    return tail.split("@")[0] if "@" in tail else head.rstrip("/").rsplit("/", 1)[-1]

def rows(path):
    keys = ("name", "opt_level", "lto", "codegen_units", "debuginfo", "debug_assertions", "overflow_checks", "panic", "strip", "incremental", "rustflags")
    return collections.Counter((name(u), u["target"]["name"], u["platform"] or "host", u["mode"]) + tuple(json.dumps(u["profile"].get(k)) for k in keys) + (tuple(u["features"]),) for u in json.load(open(path))["units"])

recorded = rows(sys.argv[1])
if sys.argv[2] == "--compare":
    other = rows(sys.argv[3])
    missing, extra = recorded - other, other - recorded
    print(f"units recorded {sum(recorded.values())}, now {sum(other.values())}; differing {sum(missing.values())} / {sum(extra.values())}")
    for row in list(missing)[:4]:
        print("RECORDED", row)
        for near in [e for e in extra if e[:4] == row[:4]][:1]:
            print("NOW     ", near)
    raise SystemExit(0)

units = json.load(open(sys.argv[1]))["units"]
levels = collections.defaultdict(collections.Counter)
base = {}
for unit in units:
    profile = unit["profile"]
    if unit["platform"]:
        levels[unit["pkg_id"]][profile["opt_level"]] += 1
for unit in units:
    profile = unit["profile"]
    if not unit["platform"] and unit["pkg_id"] not in levels and profile["opt_level"] != "0":
        levels[unit["pkg_id"]][profile["opt_level"]] += 1
quote = lambda text: '"' + text + '"'
level = lambda value: quote(value) if value in ("s", "z") else value
lines = ["[profile.release]", 'opt-level = "s"', 'lto = "off"', "codegen-units = 16", "debug = 0", 'strip = "symbols"', "incremental = false", "debug-assertions = false", "overflow-checks = false", 'panic = "unwind"', "", "[profile.release.build-override]", "codegen-units = 256", "opt-level = 0"]
for package_id, counter in sorted(levels.items()):
    value = counter.most_common(1)[0][0]
    if value != "s":
        lines += ["", f"[profile.release.package.{quote(name({'pkg_id': package_id}))}]", f"opt-level = {level(value)}"]
open(sys.argv[2], "w").write("\n".join(lines) + "\n")
print("package overrides", sum(1 for line in lines if line.startswith("[profile.release.package.")))
