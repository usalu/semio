"""🔐️ Merges two Cargo.lock files over their base, package by package and dependency by dependency. Usage: merge-locks.py <base> <ours> <theirs> <out>; clashes end the run without output."""
import re, sys
def parse(path):
    head, *blocks = open(path, encoding="utf8").read().split("[[package]]\n"); out = {}
    for block in blocks:
        name, version = (re.search(rf'^{field} = "(.+?)"', block, re.M).group(1) for field in ("name", "version")); source = re.search(r'^source = "(.+?)"', block, re.M)
        listed = re.search(r"^dependencies = \[\n(.*?)^\]", block, re.M | re.S)
        out[name, version, source.group(1) if source else ""] = (re.sub(r"^dependencies = \[\n.*?^\]\n?", "", block, flags=re.M | re.S).rstrip("\n"), frozenset(re.findall(r'^ "(.+?)",', listed.group(1), re.M)) if listed else frozenset())
    return head, out
(head, base), (_, ours), (other, theirs) = map(parse, sys.argv[1:4]); clashes = [] if head == other else ["header"]; merged = {}
for key in base.keys() | ours.keys() | theirs.keys():
    a, b, c = ours.get(key), theirs.get(key), base.get(key)
    if a == b or b == c: pick = a
    elif a == c: pick = b
    elif None in (a, b) or a[0] != b[0]: clashes.append(key); continue
    else: old = c[1] if c else frozenset(); pick = (a[0], (a[1] & b[1]) | ((a[1] ^ b[1]) - old))
    if pick: merged[key] = pick
number = lambda key: (key[0], [int(part) if part.isdigit() else 0 for part in re.split(r"[.+-]", key[1])[:3]], key[1], key[2])
if clashes: sys.exit(f"clashes: {clashes}")
names = {key[0] for key in merged}; lost = {(key[0], one) for key, pick in merged.items() for one in pick[1] if one.split(" ")[0] not in names}
if lost: sys.exit(f"without package: {sorted(lost)[:20]}")
text = lambda pick: "[[package]]\n" + pick[0] + "\n" + ("dependencies = [\n" + "".join(f' "{one}",\n' for one in sorted(pick[1])) + "]\n" if pick[1] else "")
open(sys.argv[4], "w", encoding="utf8").write(head + "\n".join(text(merged[key]) for key in sorted(merged, key=number)))
print(f"{len(base)} base, {len(ours)} ours, {len(theirs)} theirs, {len(merged)} merged")
