"""🐍️ Independent oracle of the rustc gate laws: reads the language-agnostic cases and the policy, recomputes every verdict in Python and fails on the first disagreement. Also checks the policy against the build policy it mirrors.
@see ../🔣️.json
"""
import json, os, sys

here = os.path.dirname(os.path.abspath(__file__))
tests = os.path.dirname(here)
module = os.path.dirname(tests)
laws = json.load(open(os.path.join(tests, "🔣️.json"), encoding="utf8"))
policy = json.load(open(os.path.join(module, "🔣️policy.json"), encoding="utf8"))
failures = []


def check(group, name, actual, expected):
    if actual != expected:
        failures.append(f"{group} / {name}: got {actual!r}, expected {expected!r}")


for c in laws["slotCount"]:
    forced = c["forced"]
    slots = max(1, forced if forced is not None else c["cores"] // c["perSlot"])
    check("slotCount", c["name"], slots, c["slots"])
for c in laws["floor"]:
    value = c["total"] * c["basisPoints"] // 10000
    check("floor", c["name"], min(max(value, c["minimum"]), max(c["maximum"], c["minimum"])), c["megabytes"])
for c in laws["memoryAdmits"]:
    admits = c["index"] == 0 or c["available"] is None or c["available"] >= c["floor"] + c["estimate"]
    check("memoryAdmits", c["name"], admits, c["admits"])
for c in laws["passthrough"]:
    a = c["arguments"]
    passes = not a or any(x in ("-vV", "-V", "--version", "-h", "--help", "--print") or x.startswith("--print=") for x in a)
    check("passthrough", c["name"], passes, c["passes"])
for c in laws["ticketName"]:
    check("ticketName", c["name"], "%039d-%010d" % (c["nanoseconds"], c["pid"]), c["name_"])
for c in laws["position"]:
    ahead = sum(1 for n, alive in c["tickets"] if alive and n < c["mine"])
    check("position", c["name"], ahead, c["ahead"])
for c in laws["poll"]:
    check("poll", c["name"], min(2 * (1 << min(c["polls"], 16)), 50), c["milliseconds"])

agreement = laws["policyAgreement"]
build = json.load(open(os.path.normpath(os.path.join(module, agreement["buildPolicy"])), encoding="utf8"))
host = build["hostCapacity"]
for key, source in agreement["buildKeys"].items():
    mirrored = host["memory"].get(source, host["estimates"].get(source))
    check("policyAgreement", key, policy[key], mirrored)

if failures:
    print("\n".join(failures))
    sys.exit(1)
print("rustc gate oracle: all laws agree")
