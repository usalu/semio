"""🙈️ Lists every put of a machine that replaced another machine's version without naming it as its base, with the lines the put dropped and added against that version, the lines still missing in the worktree, and whether the put is an older published version. Usage (checkout root): blind-puts.py <origin> <since-ms> [details.txt]."""
import collections, datetime, difflib, glob, json, os, sys
origin, since = sys.argv[1], sys.argv[2]
root = "/Volumes/semio-store/v1/"
events = collections.defaultdict(list)
for name in glob.glob(root + "origins/*/segments/*"):
    if os.path.basename(name).startswith("._"): continue
    for line in open(name, errors="replace"):
        if '"put"' not in line and '"delete"' not in line: continue
        try: event = json.loads(line)
        except ValueError: continue
        if "path" in event: events[event["path"]].append((event["hlc"], event.get("sha256"), event.get("base")))
def lines(sha):
    if sha is None: return []
    try: return open(f"{root}blobs/{sha[:2]}/{sha}", encoding="utf8").read().split("\n")
    except (OSError, UnicodeDecodeError): return None
when = lambda hlc: datetime.datetime.fromtimestamp(int(hlc[:13]) / 1000).strftime("%d %H:%M")
puts, blind, details = 0, [], []
for path, history in events.items():
    history.sort()
    for index, (hlc, sha, base) in enumerate(history):
        if hlc.split("-", 2)[2] != origin or hlc < since or sha is None: continue
        puts += 1
        if not index: continue
        before = history[index - 1]
        if before[1] in (sha, base) or before[0].split("-", 2)[2] == origin: continue
        old, new = lines(before[1]), lines(sha)
        if old is None or new is None: blind.append((None, None, None, path, hlc, before, False)); continue
        delta = [line for line in difflib.ndiff(old, new) if line[:2] in ("- ", "+ ") and line[2:].strip()]
        try: live = set(open(path, encoding="utf8").read().split("\n"))
        except (OSError, UnicodeDecodeError): live = set()
        dropped = [line[2:] for line in delta if line[0] == "-"]
        blind.append((len(dropped), sum(line[0] == "+" for line in delta), sum(line not in live for line in dropped), path, hlc, before, any(sha == item[1] for item in history[:index])))
        details.append(f"### {path}\n" + "\n".join(line[:300] for line in delta))
print("puts", puts, "blind", len(blind))
for dropped, added, missing, path, hlc, before, repeated in sorted(blind, key=lambda row: -(row[2] or 0)): print(f"-{dropped} +{added} still missing {missing}", when(hlc), "over", before[0].split("-", 2)[2], when(before[0]), "OLDER VERSION" if repeated else "", path)
if len(sys.argv) > 3: open(sys.argv[3], "w").write("\n\n".join(details))
