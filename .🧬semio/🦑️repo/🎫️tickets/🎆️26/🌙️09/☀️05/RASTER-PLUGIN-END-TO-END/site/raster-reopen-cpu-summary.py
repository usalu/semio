"""🕰️ Summarizes sampled CPU time in Chromium traces from the Raster reopen gate."""

import argparse
from collections import Counter, defaultdict
import json
from pathlib import Path


def summarize(path):
    """🔬️ Reports self time and WebAssembly sample time per Chromium thread."""
    trace = json.loads(path.read_bytes())
    if "traceEvents" not in trace:
        summarize_page(trace)
        return
    summarize_guest(trace["traceEvents"])
    profiles = defaultdict(lambda: {"nodes": {}, "samples": Counter()})
    threads = {}
    for event in trace["traceEvents"]:
        thread = (event.get("pid"), event.get("tid"))
        if event["name"] == "thread_name":
            threads[thread] = event["args"]["name"]
        if event["name"] != "ProfileChunk":
            continue
        data = event.get("args", {}).get("data", {})
        cpu = data.get("cpuProfile", {})
        profile = profiles[(*thread, event.get("id"))]
        profile["nodes"].update((node["id"], node) for node in cpu.get("nodes", []))
        samples, times = cpu.get("samples", []), data.get("timeDeltas", [])
        if len(samples) != len(times):
            raise ValueError(f"Different counts of samples and times in {path.name}")
        for sample, microseconds in zip(samples, times):
            profile["samples"][sample] += microseconds

    if not profiles:
        raise ValueError(f"No CPU profiles in {path.name}")
    for (pid, tid, _), profile in profiles.items():
        labels = Counter()
        for sample, microseconds in profile["samples"].items():
            frame = profile["nodes"].get(sample, {}).get("callFrame", {})
            label = (frame.get("functionName", "(unknown)"), frame.get("url", ""), frame.get("lineNumber"))
            labels[label] += microseconds
        total = sum(labels.values())
        if not total:
            continue
        idle = sum(time for (label, _, _), time in labels.items() if label == "(idle)")
        wasm_self = sum(time for (_, url, _), time in labels.items() if url.startswith("wasm:"))
        print(f"{threads.get((pid, tid), 'thread')} {pid}/{tid} sampled {total/1e6:.2f} s, idle {idle/1e6:.2f} s, Wasm self {wasm_self/1e6:.2f} s")
        for (label, url, line), time in labels.most_common(10):
            print(f"  {time/1e6:6.2f} s {label} {url}:{line if line is not None else ''}")


def summarize_page(profile):
    """🖥️ Attributes page-only V8 samples to their immediate JavaScript caller."""
    nodes = {node["id"]: node for node in profile["nodes"]}
    parents = {child: node["id"] for node in nodes.values() for child in node.get("children", [])}
    totals, layout = Counter(), Counter()
    for sample, microseconds in zip(profile["samples"], profile["timeDeltas"], strict=True):
        frame = nodes[sample]["callFrame"]
        name = frame["functionName"]
        totals[name] += microseconds
        if name == "getBoundingClientRect":
            caller = nodes.get(parents.get(sample), {}).get("callFrame", {})
            site = (caller.get("functionName", ""), caller.get("url", ""), caller.get("lineNumber"), caller.get("columnNumber"))
            layout[site] += microseconds
    for name, duration in totals.most_common(10):
        print(f"{duration/1e6:6.3f} s {name}")
    for (name, url, line, column), duration in layout.most_common(8):
        print(f"{duration/1e6:6.3f} s layout caller {name} {url}:{line}:{column}")


def summarize_guest(events):
    """🧮️ Totals paired guest spans grouped by command page size and drive outcome."""
    pending = defaultdict(list)
    durations = Counter()
    turns = Counter()
    for event in sorted((row for row in events if row["name"] == "semio.hop.worker.guest"), key=lambda row: row["ts"]):
        key = (event["pid"], event["tid"], event["id2"]["local"])
        if event["ph"] in ("b", "n"):
            detail = json.loads(event["args"]["detail"])
            group = (detail["commandPageBytes"], detail["driveStopped"])
            turns[group] += 1
            if event["ph"] == "b":
                pending[key].append((event["ts"], group))
        elif event["ph"] == "e" and pending[key]:
            start, group = pending[key].pop()
            durations[group] += event["ts"] - start
    for (size, stop), duration in durations.most_common(8):
        print(f"Guest with {size} page bytes, {stop}, {turns[size, stop]} turns, {duration/1e6:.3f} s")


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("trace", type=Path)
    summarize(cli.parse_args().trace)
