"""📸️ Records what the hub can see of a machine that may hold unsent work, or compares two records. Read only. Usage: python3 -I what-is-there.py <worker> <output.json> | --compare <before.json> <after.json>; exit 1 when a text of its own was lost, its sync started anew or a healer acted since."""
import glob, json, os, sys, time

STORE = "/Users/Shared/semio-store/v1/"


def record(worker):
    base = f"{STORE}origins/{worker}/"
    load = lambda name: json.load(open(base + name, encoding="utf8"))
    attest, activity, memory, ready = load("attest.json"), load("activity.json"), load("memory.json"), load("ready.json")
    lost = set()
    for path in glob.glob(f"{STORE}origins/*/conflicts.json"):
        try:
            lost |= {row["path"] + " " + row["loserSha256"] for row in json.load(open(path, encoding="utf8"))["conflicts"] if row["loserOrigin"] == worker}
        except (OSError, ValueError, KeyError):
            pass
    healers = [row for path in glob.glob(f"{STORE}fleet/heal/audit/*.jsonl") for line in open(path, encoding="utf8", errors="replace") if f'"peer":"{worker}"' in line for row in [json.loads(line)] if row["atMs"] > (time.time() - 86400) * 1000]
    return {
        "at": time.strftime("%Y-%m-%dT%H:%M:%S"), "worker": worker, "syncStartedMs": activity["startedMs"], "roundS": activity["turnMs"] / 1000,
        "diskGiB": round(memory["host"]["swapVolumeFreeMegabytes"] / 1024, 1), "availableMB": memory["host"]["availableMegabytes"], "swapMB": memory["host"]["swapUsedMegabytes"], "level": memory["level"], "ready": ready["state"],
        "attest": {key: value for key, value in attest.items() if isinstance(value, (str, int, float, bool)) and key != "wallMs"},
        "segments": {name: os.path.getsize(base + "segments/" + name) for name in sorted(os.listdir(base + "segments"))[-3:]},
        "lost": sorted(lost), "healers": sorted({f"{row['atMs']} {row['healer']} {row['action']} {row.get('outcome')}" for row in healers}),
    }


if sys.argv[1] == "--compare":
    before, after = (json.load(open(path, encoding="utf8")) for path in sys.argv[2:4])
    new, acted = sorted(set(after["lost"]) - set(before["lost"])), [row for row in sorted(set(after["healers"]) - set(before["healers"])) if "heads-republish" not in row]
    for key in ("at", "roundS", "diskGiB", "availableMB", "swapMB", "level", "ready", "attest", "segments"):
        if before[key] != after[key]:
            print(key, before[key], "->", after[key])
    print("sync started anew" if before["syncStartedMs"] != after["syncStartedMs"] else "same sync process", "| texts of its own lost since:", len(new), "| healer actions since:", len(acted))
    print("\n".join(new + acted))
    sys.exit(1 if new or acted or before["syncStartedMs"] != after["syncStartedMs"] else 0)
data = record(sys.argv[1])
with open(sys.argv[2], "w", encoding="utf8") as handle:
    json.dump(data, handle, ensure_ascii=False, indent=1)
print({key: value if not isinstance(value, list) else len(value) for key, value in data.items()})
