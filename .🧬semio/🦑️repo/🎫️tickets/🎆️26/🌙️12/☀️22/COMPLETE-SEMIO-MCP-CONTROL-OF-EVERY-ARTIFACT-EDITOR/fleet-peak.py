"""🏔️ Records the memory of the Cargo processes of a running fleet request beside the crate it compiles, until the request ends: python3 fleet-peak.py <request log> <crate that links>. Every sample goes to <request log>.memory.tsv; at the end the peak before the linking crate, the peak from its start on, and the times of both. The worker writes its record every few seconds, so a short spike can be missed."""
import json, os, re, subprocess, sys, time

LOG, LINKS = sys.argv[1], sys.argv[2]
OUT, rows, seen = LOG + ".memory.tsv", [], 0


text = part = ""


def asked():
    listed = subprocess.run(["ps", "axo", "command=", "-ww"], capture_output=True, text=True, errors="replace").stdout
    return any("fleet-try.py" in line and os.path.basename(LOG) in line for line in listed.split("\n"))


while asked():
    if not os.path.exists(LOG):
        time.sleep(3)
        continue
    text = open(LOG, encoding="utf8", errors="replace").read()
    part = text[text.rfind("\n== ") + 1 :]
    worker = re.search(r"(?m)^cargo carried accepted by (g1-\S+?)\.", part)
    over = re.search(r"(?m)^(\[[^\]]*\] cargo carried: returning the result|cargo carried finished|g1-\S+: declined|no worker could|Run \S+ ended with exit code)", part)
    if not worker:
        time.sleep(3)
        continue
    try:
        record = json.load(open(f"/Volumes/semio-store/v1/origins/{worker[1]}/memory.json", encoding="utf8"))
        kinds = record["subjects"]["byKind"]
        if record["atMs"] != seen:
            seen = record["atMs"]
            crates = re.findall(r"^ *Compiling (\S+)", part, re.M)
            rows.append((seen / 1000, kinds.get("cargo", {}).get("megabytes", 0), record["host"]["availableMegabytes"], len(crates), crates[-1] if crates else "-", LINKS in crates))
            with open(OUT, "a", encoding="utf8") as file:
                file.write("\t".join([time.strftime("%H:%M:%S", time.localtime(seen / 1000)), worker[1], *map(str, rows[-1][1:])]) + "\n")
    except (OSError, ValueError, KeyError):
        pass
    if over and over[0].startswith(("g1-", "no worker")):
        time.sleep(3)
        continue
    if over:
        break
    time.sleep(2)

for name, part in (("before the link crate", [row for row in rows if not row[5]]), ("from the link crate on", [row for row in rows if row[5]])):
    if part:
        top = max(part, key=lambda row: row[1])
        print(f"{name}: peak {top[1]} MB at {time.strftime('%H:%M:%S', time.localtime(top[0]))} beside {top[4]}, {len(part)} samples over {part[-1][0] - part[0][0]:.0f} s, least available on the machine {min(row[2] for row in part)} MB")
print(re.sub(r"\s+", " ", " | ".join(re.findall(r"^\[.*(?:running on|returning).*$|^cargo carried finished.*$|^.*artifact file.*$", part if isinstance(part, str) else text[text.rfind("\n== ") + 1 :], re.M)[-6:]))[:900])
