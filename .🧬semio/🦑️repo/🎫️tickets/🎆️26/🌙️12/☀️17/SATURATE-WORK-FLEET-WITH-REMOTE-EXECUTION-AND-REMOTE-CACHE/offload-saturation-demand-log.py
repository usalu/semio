"""📊️ Counts, for a window of the scheduler log, the events and per machine why a declined action found no room."""
import collections, datetime, re, sys

path, since = sys.argv[1], sys.argv[2]
events, causes, per, refusals, totals, unmatched = collections.Counter(), collections.Counter(), collections.Counter(), collections.Counter(), collections.Counter(), []
needs, first, last = [], None, None
for line in open(path, errors="replace"):
    m = re.match(r"(\d{4}-\d\d-\d\dT[\d:.]+Z) scheduler (\w[\w-]*): (.*)", line)
    if not m or m[1] < since:
        continue
    at, event, detail = m.groups()
    first, last = first or at, at
    events[event] += 1
    if event == "declined":
        head = re.search(r"(\d+) workers, (\d+) compatible( \(pinned to [\w-]+\))?, (\d+) with headroom, (\d+) eligible(.*)", detail)
        if not head:
            causes["other: " + detail[:90]] += 1
            continue
        totals["pinned" if head[3] else "unpinned"] += 1
        for part in head[6].lstrip("; ").split("; "):
            names = re.findall(r"g1-[\w]+", part.split(":")[0])
            why = part.split(":", 1)[-1].split(" / ")[0].strip()
            need = re.search(r"needs (\d+) MB", why)
            kind = ("host capacity ledger" if "capacity ledger" in why else "warden" if "warden" in why.lower() else "swap" if "swap" in why.lower() else "pressure" if "pressure" in why.lower() else "physically free memory" if need else "serves only recovery" if "recovery operations" in why else "not ready for gate work" if "not ready for gate" in why else "no need report" if "no report" in why else "excluded (requester/pin/tried)" if re.search(r"excluded|requester|tried|pinned", part) else why[:70])
            if names:
                causes[kind] += len(names)
                for n in names:
                    per[(n, kind)] += 1
    elif event == "refused":
        r = re.search(r" by ([\w.-]+?)(\.fritz\.box)?-\d+: ([\w-]+)", detail)
        refusals[r[3] if r else detail[:60]] += 1
print("window", first, last)
print("events", dict(events))
print("declined pinned/unpinned", dict(totals))
print("machine-reasons over all declines")
for k, v in causes.most_common(14):
    print(f"  {v:6d} {k}")
print("refusals by cause", dict(refusals.most_common(10)))
