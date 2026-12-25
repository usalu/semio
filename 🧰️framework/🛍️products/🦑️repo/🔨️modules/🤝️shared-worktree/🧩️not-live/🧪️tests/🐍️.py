"""🔮️ Second oracle of the not-live finding: prints the entries of the fixture given as argument."""
import json, sys

fixture = json.load(open(sys.argv[1], encoding="utf-8"))
rows, live, found = fixture["rows"], fixture["live"], []
now, puts = fixture["nowMs"], fixture["puts"]
for path in sorted({row["path"] for row in rows}):
    here = [row for row in rows if row["path"] == path]
    stale = [row for row in here if row.get("reason") == "stale-writer"]
    if not stale:
        continue
    new = max(stale, key=lambda row: (row["hlc"], row["wallMs"]))
    since = min(row["wallMs"] for row in stale if row["hlc"] == new["hlc"])
    if live[path] == new["sha256"] or any(row["head"] == new["sha256"] and row["wallMs"] >= since for row in here):
        continue
    refused = {row["hlc"] for row in here}
    moved = any(put["origin"] == new["origin"] and put["path"] == path and put["hlc"] > new["hlc"] and put["sha256"] != new["sha256"] and int(put["hlc"].split("-")[0]) <= now - 60_000 and put["hlc"] not in refused for put in puts)
    if moved or now - since >= 12 * 3600 * 1000:
        continue
    winner = next((row["origin"] for row in here if row["sha256"] == new["head"]), None)
    found.append({"path": path, "origin": new["origin"], "hlc": new["hlc"], "sha256": new["sha256"], "winner": {"sha256": new["head"], "origin": winner}, "live": live[path], "sinceMs": since, "winnerIsLive": live[path] == new["head"]})
json.dump(found, sys.stdout)
