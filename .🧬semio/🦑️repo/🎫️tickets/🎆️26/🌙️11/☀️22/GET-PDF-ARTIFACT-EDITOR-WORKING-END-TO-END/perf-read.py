"""🔬️ Reads the trace of perf-profile.ts: per phase and thread the CPU time by owner and function, the timers installed, and the gaps in which no renderer thread ran together with what ended them: perf-read.py <folder> [phase…]."""
import collections, json, sys

folder = sys.argv[1]
events = json.load(open(folder + "/trace.json"))
events = events["traceEvents"] if isinstance(events, dict) else events
renderers = {e["pid"] for e in events if e.get("name") == "process_name" and e["args"]["name"] == "Renderer"}
names = {(e["pid"], e["tid"]): e["args"]["name"] for e in events if e.get("name") == "thread_name"}
marks = {e["args"]["data"]["message"]: (e["ts"], e["pid"]) for e in events if e.get("name") == "TimeStamp"}
phases = {name[6:]: (ts, marks["end:" + name[6:]][0]) for name, (ts, _) in marks.items() if name.startswith("begin:") and "end:" + name[6:] in marks}
page = next(pid for _, (_, pid) in marks.items())
first = min(e["ts"] for e in events if e.get("pid") == page and e.get("ts", 0) > 0)
if "open" in phases:
    phases = {"boot": (first, phases["open"][0] - 1_500_000), **phases}

profiles, urls = {}, collections.defaultdict(collections.Counter)
for e in events:
    if e.get("name") == "Profile":
        profiles[(e["pid"], e["id"])] = {"tid": e["tid"], "at": e["args"]["data"]["startTime"], "nodes": {}, "samples": []}
for e in events:
    if e.get("name") != "ProfileChunk" or (e["pid"], e["id"]) not in profiles:
        continue
    profile, data = profiles[(e["pid"], e["id"])], e["args"]["data"]
    for node in data.get("cpuProfile", {}).get("nodes", []):
        profile["nodes"][node["id"]] = node
    for node, delta in zip(data.get("cpuProfile", {}).get("samples", []), data.get("timeDeltas", [])):
        profile["at"] += delta
        profile["samples"].append((profile["at"], node, delta))


def owner(frame):
    url = frame.get("url", "")
    name = frame.get("functionName", "") or "(anonymous)"
    if name in ("(idle)", "(program)", "(garbage collector)", "(root)"):
        return name, name
    if url.startswith("wasm://") or frame.get("codeType") == "wasm":
        return "wasm " + url.rsplit("/", 1)[-1][:48], name
    return "js " + (url.rsplit("/", 1)[-1][:48] or "native"), name


def label(key):
    seen = urls.get(key)
    return f"{names.get(key, '?')} [{', '.join(url for url, _ in seen.most_common(2))}]" if seen else names.get(key, "?")


for profile_key, profile in profiles.items():
    key = (profile_key[0], profile["tid"])
    for node in profile["nodes"].values():
        url = node["callFrame"].get("url", "")
        if url.startswith("http"):
            urls[key][url.rsplit("/", 1)[-1][:40]] += 1

wanted = sys.argv[2:] or list(phases)
for phase in wanted:
    start, end = phases[phase]
    print(f"\n=== {phase}: {(end - start) / 1000:.0f} ms")
    for profile_key, profile in profiles.items():
        key = (profile_key[0], profile["tid"])
        if key[0] != page:
            continue
        by_owner, by_function = collections.Counter(), collections.Counter()
        for at, node, delta in profile["samples"]:
            if start <= at <= end:
                who, what = owner(profile["nodes"][node]["callFrame"])
                by_owner[who] += delta
                by_function[(who, what)] += delta
        busy = sum(v for k, v in by_owner.items() if k != "(idle)")
        if busy < 0.02 * (end - start) and busy < 30_000:
            continue
        print(f"-- {label(key)} busy {busy / 1000:.0f} ms")
        print("   " + "; ".join(f"{k} {v / 1000:.0f}" for k, v in by_owner.most_common(7) if k != "(idle)"))
        print("   top: " + "; ".join(f"{w[1][:60]} ({w[0][:24]}) {v / 1000:.0f}" for w, v in by_function.most_common(12) if w[0] != "(idle)"))
    spans = sorted((e["ts"], e["ts"] + e.get("dur", 0), e["tid"]) for e in events if e.get("pid") == page and e.get("ph") == "X" and e.get("name", "").endswith("RunTask") and e["ts"] < end and e["ts"] + e.get("dur", 0) > start)
    covered, gaps = start, []
    for begin, finish, tid in spans:
        if begin > covered:
            gaps.append((begin - covered, covered, tid))
        covered = max(covered, finish)
    if end > covered:
        gaps.append((end - covered, covered, None))
    quiet = sum(g[0] for g in gaps)
    print(f"-- no renderer task running: {quiet / 1000:.0f} ms of {(end - start) / 1000:.0f}")
    timers = {(e["pid"], e["tid"], e["args"]["data"]["timerId"]): e["args"]["data"] for e in events if e.get("name") == "TimerInstall" and e.get("pid") == page}
    for length, at, tid in sorted(gaps, key=lambda g: -g[0])[:6]:
        if length < 40_000:
            break
        after = [e for e in events if e.get("pid") == page and e.get("tid") == tid and at + length - 50 <= e.get("ts", 0) <= at + length + 3000 and e.get("name") in ("TimerFire", "FunctionCall", "EventDispatch", "FireAnimationFrame", "ResourceReceiveResponse", "v8.callFunction")]
        woke = []
        for e in after[:4]:
            data = e.get("args", {}).get("data", {})
            if e["name"] == "TimerFire":
                woke.append(f"TimerFire {timers.get((page, tid, data.get('timerId')), {}).get('timeout', '?')} ms")
            else:
                woke.append(f"{e['name']} {data.get('type', '')} {data.get('functionName', '')} {data.get('url', '').rsplit('/', 1)[-1][:40]}:{data.get('lineNumber', '')}")
        print(f"   gap {length / 1000:.0f} ms at +{(at - start) / 1000:.0f} ms, ended on {label((page, tid))}: {woke}")
    installed = collections.Counter((names.get((page, e["tid"]), "?")[:24], e["args"]["data"].get("timeout"), e["args"]["data"].get("singleShot")) for e in events if e.get("name") == "TimerInstall" and e.get("pid") == page and start <= e["ts"] <= end)
    print("-- timers installed (thread, ms, once): " + "; ".join(f"{k} x{v}" for k, v in installed.most_common(10)))
    tasks = collections.Counter(tid for begin, _, tid in spans if begin >= start)
    print("-- tasks per thread: " + "; ".join(f"{label((page, tid))[:60]} x{n}" for tid, n in tasks.most_common(6)))
