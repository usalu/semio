"""🩹 Restores source files that are older locally than the newest group snapshot entry, from the replica store blobs; newer local edits are kept."""
import hashlib, json, os, sys, glob, shutil
root, store, apply = sys.argv[1], sys.argv[2], sys.argv[3] == "apply"
prefixes = tuple(sys.argv[4:])
snap = max(glob.glob(f"{store}/v1/snapshots/g1-server/*.json"), key=os.path.getmtime)
manifest = json.load(open(snap))["manifest"]
restored, kept, unavailable = [], [], []
for path, entry in manifest.items():
    if not path.startswith(prefixes) or entry["operation"] != "put": continue
    local = os.path.join(root, path)
    present = os.path.isfile(local)
    if present and hashlib.sha256(open(local, "rb").read()).hexdigest() == entry["sha256"]: continue
    entry_ms = int(entry["hlc"].split("-")[0])
    if present and os.path.getmtime(local) * 1000 > entry_ms:
        kept.append(path); continue
    blob = f"{store}/v1/blobs/{entry['sha256'][:2]}/{entry['sha256']}"
    if not os.path.isfile(blob):
        unavailable.append(path); continue
    restored.append(path)
    if apply:
        os.makedirs(os.path.dirname(local), exist_ok=True)
        shutil.copyfile(blob, local)
        if entry.get("executable"): os.chmod(local, 0o755)
print(json.dumps({"snapshot": os.path.basename(snap), "apply": apply, "restored": restored, "keptNewerLocal": kept, "unavailable": unavailable}, ensure_ascii=False, indent=1))
