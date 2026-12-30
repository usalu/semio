"""🔬️ Splits one open-profile.ts trace into phases by the functions on each guest sample's stack: open-profile-read.py <folder> <long|images>.

Own time is the sample's leaf function. A sample belongs to the first phase, in the order of PHASES, that any frame of its stack names.
The window of a phase runs from its first to its last sample, so windows may overlap. Turns are worker messages the window received."""
import collections, json, re, sys

PHASES = [
    ("thumbnails", r"[Tt]humbnail"),
    ("digest", r"GraphDigest|original_custody|Stash"),
    ("genesis", r"[Gg]enesis"),
    ("snapshot", r"pack_export|PackExport|BorrowedPackDocument|share_stream_bodies|native_pack_source"),
    ("decode", r"NaturalPdfDecoder|PdfFilePreparation|PdfByteGraph|DocumentLift|PageProgram|InterpretedStream|decode_natural"),
    ("transfer", r"natural_source|NaturalFilePagedSource|admit_input|natural_file_input"),
    ("store write", r"DocumentArchive|archive|install_document|publish_document|Spr|persist"),
    ("first render", r"render|reconcile|[Ss]urface|paint|scene"),
]

folder, name = sys.argv[1], sys.argv[2]
run = json.load(open(f"{folder}/{name}-open.json"))
events = json.load(open(f"{folder}/{name}-trace.json"))
events = events["traceEvents"] if isinstance(events, dict) else events
sync = next(e["ts"] for e in events if e.get("name") == "TimeStamp" and e["args"]["data"].get("message") == "sync")
offset = sync - run["marks"]["chosen"] * 1000
threads = {(e["pid"], e["tid"]): e["args"]["name"] for e in events if e.get("name") == "thread_name"}
profiles = {}
for e in events:
    if e.get("name") == "Profile":
        profiles[(e["pid"], e["id"])] = {"thread": (e["pid"], e["tid"]), "at": e["args"]["data"]["startTime"], "nodes": {}, "samples": []}
for e in events:
    if e.get("name") != "ProfileChunk" or (e["pid"], e["id"]) not in profiles:
        continue
    profile, data = profiles[(e["pid"], e["id"])], e["args"]["data"]
    for node in data.get("cpuProfile", {}).get("nodes", []):
        profile["nodes"][node["id"]] = node
    for node, delta in zip(data.get("cpuProfile", {}).get("samples", []), data.get("timeDeltas", [])):
        profile["at"] += delta
        profile["samples"].append((profile["at"], node, delta))


def guest(frame):
    return frame.get("url", "").startswith("wasm://") or frame.get("codeType") == "wasm"


def stack(nodes, node):
    while node in nodes:
        yield nodes[node]["callFrame"]
        node = nodes[node].get("parent")


own, spans, functions, unnamed = collections.Counter(), {}, collections.defaultdict(collections.Counter), 0
for profile in profiles.values():
    cache = {}
    for at, node, delta in profile["samples"]:
        if node not in cache:
            frames = list(stack(profile["nodes"], node))
            if not any(guest(f) for f in frames):
                cache[node] = None
            else:
                names = " ".join(f.get("functionName", "") for f in frames)
                phase = next((label for label, pattern in PHASES if re.search(pattern, names)), "other guest")
                cache[node] = (phase, frames[0].get("functionName", "") or "(anonymous)")
        if cache[node] is None or at < sync:
            continue
        phase, leaf = cache[node]
        own[phase] += delta
        functions[phase][leaf] += delta
        unnamed += delta if re.fullmatch(r"wasm-function\[\d+\]", leaf) else 0
        first, last = spans.get(phase, (at, at))
        spans[phase] = (min(first, at), max(last, at))

clock = lambda ts: (ts - offset) / 1000
lines = [f"OPEN {name}: {run['notice'] or 'no notice'}", f"answered after {run['marks']['answered'] - run['marks']['chosen']:.0f} ms, {len(run['turns'])} worker messages in all, memory probe on {run['probed']} worker script(s)"]
if unnamed > 0.2 * max(1, sum(own.values())):
    lines.append("THE ENGINE HAS NO FUNCTION NAMES: phases and functions below are not usable")
lines.append(f"{'phase':<14}{'own ms':>9}{'from ms':>9}{'to ms':>9}{'messages':>10}{'memory MB':>11}")
for phase, spent in sorted(own.items(), key=lambda item: spans[item[0]][0]):
    start, end = (clock(t) for t in spans[phase])
    turns = sum(start <= at <= end for at in run["turns"])
    peak = max((size for at, size in run["memory"] if start <= at <= end), default=0)
    lines.append(f"{phase:<14}{spent / 1000:>9.0f}{start - run['marks']['chosen']:>9.0f}{end - run['marks']['chosen']:>9.0f}{turns:>10}{peak / 1048576:>11.0f}")
for phase, counter in functions.items():
    lines.append(f"-- {phase}: top 15 by own time (ms)")
    lines.extend(f"   {spent / 1000:>8.0f}  {function[:200]}" for function, spent in counter.most_common(15))
overflow = [text for text in run["said"] + run["faults"] if "byte progress overflow" in text]
lines.append(f"overflow diagnostic: {overflow[0] if overflow else 'none seen'}")
lines.extend(f"said: {text[:300]}" for text in run["said"][:40])
open(f"{folder}/{name}-phases.txt", "w").write("\n".join(lines) + "\n")
print("\n".join(lines))
