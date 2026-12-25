"""Add the new crates to the staged workspace manifest, and list what else they ask of it."""
import json, os, re, sys
out, bun = sys.argv[1], os.path.expanduser("~")
stage = bun + "/.local/share/semio/g1m03-web-tui-stage"
need = json.load(open(out + "/console-need.json"))
body = open(stage + "/tree/Cargo.toml").read(); theirs = open(out + "/tree/Cargo.toml").read()
def table(text):
    found = re.search(r"^\[workspace\.dependencies\]\n(.*?)(?=^\[)", text, re.M | re.S).group(1)
    return {line.split("=")[0].strip().strip('"'): line for line in found.splitlines() if "=" in line and not line.startswith("#")}
have, offered = table(body), table(theirs)
used, outside = set(), {}
for c in need["rows"]["new"]:
    t = open(stage + "/tree/" + c).read()
    used |= set(re.findall(r'^([A-Za-z0-9_-]+)\s*=\s*\{[^}]*workspace\s*=\s*true', t, re.M)) | set(re.findall(r'^([A-Za-z0-9_-]+)\.workspace\s*=\s*true', t.split("[dependencies]", 1)[-1], re.M))
missing = sorted(n for n in used if n not in have and n not in ("version", "edition", "rust-version", "lints"))
members = [c[: -len("/Cargo.toml")] for c in sorted(need["rows"]["new"]) if '"%s"' % c[: -len("/Cargo.toml")] not in body]
body = body.replace("members = [\n", "members = [\n" + "".join('    "%s",\n' % x for x in members), 1)
if missing:
    body = body.replace("[workspace.dependencies]\n", "[workspace.dependencies]\n" + "".join(offered[n] + "\n" for n in missing), 1)
open(stage + "/tree/Cargo.toml", "w").write(body)
print("members added", len(members), "| workspace dependencies added", missing)
