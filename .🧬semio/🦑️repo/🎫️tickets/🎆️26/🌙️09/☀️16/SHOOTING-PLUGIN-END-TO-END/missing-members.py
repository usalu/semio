"""👥️ Lists the members of the root Cargo.toml that have no manifest here, and the peer machines that hold them. Usage: missing-members.py [--apply]"""
import json, os, re, subprocess, sys

here = os.path.dirname(os.path.abspath(__file__))
members = re.findall(r'^\s+"([^"]+)",$', re.search(r"^members = \[(.*?)^\]", open("Cargo.toml", encoding="utf8").read(), re.M | re.S).group(1), re.M)
missing = [member for member in members if "*" not in member and not os.path.exists(f"{member}/Cargo.toml")]
print(len(members), "members,", len(missing), "missing")
for member in missing:
    folder = member.split("/📦️packages/")[0]
    holders = []
    for number in [*range(1, 21), 22]:
        origin = f"g1-m{number:02}"
        try:
            done = subprocess.run(["repo", "--language=en", "fleet", "mesh", "call", origin, "listing", "--input=-", "--json"], input=json.dumps({"dirs": [member]}, ensure_ascii=False), capture_output=True, text=True, timeout=25)
        except subprocess.TimeoutExpired:
            continue
        if any(line.startswith('{"ok":true') and '"Cargo.toml"' in line for line in done.stdout.split("\n")):
            holders.append(origin)
            if "--apply" in sys.argv:
                print(subprocess.run([sys.executable, f"{here}/fetch-unpublished.py", origin, "--apply", folder], capture_output=True, text=True).stdout[-300:])
                break
    print("MISSING", folder, *(holders or ["nowhere"]))
