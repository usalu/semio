"""🔎️ For every blind put of a machine: the lines the replaced version had newly added against its own base (or, without one, against the last earlier version) that are absent from the put and from the worktree, with the later puts of the file. Usage (checkout root): lost-theirs.py <origin> <since-ms> <details.txt>."""
import collections, datetime, glob, json, os, sys
origin, since, out = sys.argv[1:4]
root = "/Volumes/semio-store/v1/"
events = collections.defaultdict(list)
for name in glob.glob(root + "origins/*/segments/*"):
    if os.path.basename(name).startswith("._"): continue
    for line in open(name, errors="replace"):
        if '"put"' not in line: continue
        try: event = json.loads(line)
        except ValueError: continue
        events[event["path"]].append((event["hlc"], event["sha256"], event.get("base")))
def lines(sha):
    try: return [line.strip() for line in open(f"{root}blobs/{sha[:2]}/{sha}", encoding="utf8").read().split("\n")]
    except (OSError, UnicodeDecodeError, TypeError): return None
when = lambda hlc: datetime.datetime.fromtimestamp(int(hlc[:13]) / 1000).strftime("%d %H:%M ") + hlc.split("-", 2)[2]
report = []
for path, history in sorted(events.items()):
    history.sort()
    for index, (hlc, sha, base) in enumerate(history):
        if not index or hlc.split("-", 2)[2] != origin or hlc < since: continue
        before = history[index - 1]
        if before[1] in (sha, base) or before[0].split("-", 2)[2] == origin: continue
        root_sha = before[2] or next((item[1] for item in reversed(history[:index - 1]) if item[1] != before[1]), None)
        theirs, start, mine = lines(before[1]), lines(root_sha) if root_sha else None, lines(sha)
        if theirs is None or mine is None: report.append((-1, path, hlc, before, root_sha, [], [])); continue
        live = set(line.strip() for line in open(path, encoding="utf8", errors="replace")) if os.path.exists(path) else set()
        fresh = [line for line in theirs if len(line) > 3 and line not in set(start or [])]
        gone = [line for line in fresh if line not in live]
        report.append((len(gone) if start is not None else 10000 + len(gone), path, hlc, before, root_sha, gone, [when(item[0]) + " " + item[1][:8] for item in history[index + 1:]]))
report.sort(key=lambda row: -row[0])
with open(out, "w") as text:
    for count, path, hlc, before, start, gone, later in report:
        print(count if count < 10000 else f"{count - 10000} (no base known)", "|", when(hlc), "over", when(before[0]), "| later:", later[-3:], "|", path[-95:])
        text.write(f"### {path}\nmine {when(hlc)} | theirs {when(before[0])} {before[1]} | their base {start} | later {later}\n" + "\n".join("  " + line[:260] for line in gone) + "\n\n")
