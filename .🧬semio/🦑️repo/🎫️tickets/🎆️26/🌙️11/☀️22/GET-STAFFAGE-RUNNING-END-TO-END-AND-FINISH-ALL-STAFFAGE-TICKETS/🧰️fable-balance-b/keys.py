"""🗝️ A diagnosis, never a write: `keys.py <asset id or file.json> <clip id> <from s> <to s>` prints the keys of the window as a table of every bone channel one of them states (the pose's value where a key is silent, marked with `.`), so a kink between neighbouring keys shows."""
import json, sys
a, c, t0, t1 = sys.argv[1], sys.argv[2], float(sys.argv[3]), float(sys.argv[4])
f = a if a.endswith(".json") else f"/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/{a}/🔣️.json"
d = json.load(open(f))["asset"]
clip = next(x for x in d["clips"] if x["id"] == c)
poses = {p["id"]: p for p in d["poses"]}
keys = [k for k in clip["keys"] if t0 <= k["t"] <= t1]
chans = sorted({(b, ch) for k in keys for b, o in k.get("bones", {}).items() for ch in o} | {(b, ch) for k in keys for b, o in poses[k["pose"]].get("bones", {}).items() for ch in o})
print("t".ljust(26), " ".join(f"{k['t']:>9.4f}" for k in keys))
print("pose/ease".ljust(26), " ".join(f"{(k['pose'][:5] + '/' + k['ease'][:2]):>9}" for k in keys))
for b, ch in chans:
    row = []
    for k in keys:
        o = k.get("bones", {}).get(b, {})
        if ch in o: row.append(f"{o[ch]:>9.3f}")
        elif b in k.get("bones", {}): row.append(f"{0:>8.1f}!")
        else: row.append(f"{poses[k['pose']].get('bones', {}).get(b, {}).get(ch, 0):>8.2f}.")
    if len(set(row)) > 1: print(f"{b}.{ch[:5]}".ljust(26), " ".join(row))
print("roots", [(k["t"], poses[k["pose"]].get("root")) for k in keys])
