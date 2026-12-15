"""Builds the two draft patches of lane CLN from an edited tree (paths relative to the checkout root) against the live tree.
usage: python3 -I make-patches.py <edited-root> <out-directory>
Apply after LANDED, from the checkout root, with: patch -p1 < <patch>   (new files are created by the patch)."""
import difflib, os, sys

edited, out = sys.argv[1].rstrip("/") + "/", sys.argv[2]
root = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), *[".."] * 8)) + "/"
groups = {
    "kin-lanes.patch": lambda rel: any(part in rel for part in ("🏊️pool", "🛤️lanes", "🛤️session", "🏗️compiler/🛤️lane")),
    "fleet-cargo-check.patch": lambda rel: not any(part in rel for part in ("🏊️pool", "🛤️lanes", "🛤️session", "🏗️compiler/🛤️lane")),
}
files = sorted(os.path.relpath(os.path.join(base, name), edited) for base, _, names in os.walk(edited) for name in names)
for patch, wanted in groups.items():
    lines = []
    for rel in filter(wanted, files):
        live = root + rel
        before = open(live, encoding="utf8").read().splitlines(True) if os.path.exists(live) else []
        after = open(edited + rel, encoding="utf8").read().splitlines(True)
        if before == after:
            continue
        lines += difflib.unified_diff(before, after, "a/" + rel if before else "/dev/null", "b/" + rel, n=2)
    open(os.path.join(out, patch), "w", encoding="utf8").write("".join(lines))
    print(patch, len(lines))
