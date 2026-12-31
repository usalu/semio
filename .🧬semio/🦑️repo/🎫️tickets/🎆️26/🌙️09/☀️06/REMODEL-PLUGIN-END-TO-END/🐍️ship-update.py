"""📤️ Updates the Remodel Pages checkout from one installed build to the next. usage: ship-update.py <previous audit> <next audit> <next site> <checkout> [--apply]

Only files that still equal the previous build are replaced or removed; every file is verified against the next audit afterwards.
https://docs.python.org/3/library/os.html#os.replace"""
import hashlib, json, os, shutil, sys
from pathlib import Path
previous, following = (json.loads(Path(path).read_text())["inventory"] for path in sys.argv[1:3])
site, checkout, apply = Path(sys.argv[3]), Path(sys.argv[4]), "--apply" in sys.argv
if checkout.name != "remodel.semio-tech.com" or (checkout / "CNAME").read_text().strip() != checkout.name:
    raise SystemExit("not the Remodel Pages checkout")
def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest() if path.is_file() else None
checkout_metadata = {"CNAME", "README.md"}
old, new = ({row["path"]: row["sha256"] for row in rows if row["path"] not in checkout_metadata} for rows in (previous, following))
if any(digest(site / path) != sha for path, sha in new.items()):
    raise SystemExit("the site changed after its audit")
write = [path for path, sha in new.items() if digest(checkout / path) != sha]
remove = [path for path in old if path not in new and (checkout / path).is_file()]
foreign = [path for path in write + remove if digest(checkout / path) not in (None, old.get(path))]
if foreign:
    raise SystemExit("files differ from the installed build: " + ", ".join(foreign[:5]))
print(json.dumps({"write": len(write), "remove": len(remove), "unchanged": len(new) - len(write), "applied": apply}))
if apply:
    for path in sorted(write, key=lambda path: path == "index.html"):
        target = checkout / path
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(site / path, target.with_name(target.name + ".next"))
        os.replace(target.with_name(target.name + ".next"), target)
    for path in remove:
        (checkout / path).unlink()
    wrong = [path for path, sha in new.items() if digest(checkout / path) != sha]
    if wrong:
        raise SystemExit("verification failed: " + ", ".join(wrong[:5]))
    print("verified", len(new), "files")
