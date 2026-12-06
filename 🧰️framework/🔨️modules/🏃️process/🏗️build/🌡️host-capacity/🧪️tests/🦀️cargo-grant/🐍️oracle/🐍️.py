"""🦀 Independent model of the cargo grant rules.

Reads cases as JSON on stdin ({"lineage": [...], "jobs": [...], "caps": [...], "toolchains": [...]}) and answers every
case once more: the class names a Cargo command line learns its memory under, the jobs it asks for, its explicit job
flags capped at a grant, and the toolchain a rust-toolchain.toml pins, parsed independently with Python's tomllib.
"""
import argparse
import json
import re
import sys
import tomllib


def own(arguments):
    return arguments[: arguments.index("--")] if "--" in arguments else arguments


def lineage(arguments):
    head = own(arguments)
    parser = argparse.ArgumentParser(add_help=False)
    for option in ("--color", "--config", "-C", "-Z"):
        parser.add_argument(option, action="append")
    _, command = parser.parse_known_args(head)
    subcommand = next((arg for arg in command if not arg.startswith(("-", "+"))), "")
    part = None
    for i, a in enumerate(head):
        if a in ("-p", "--package") and i + 1 < len(head):
            part = head[i + 1]
        elif a.startswith("--package="):
            part = a[len("--package="):]
        elif a in ("--workspace", "--all"):
            part = "workspace"
        if part is not None:
            break
    result = ["cargo"]
    for name in (subcommand, part or ""):
        if name:
            result.append(result[-1] + ":" + re.sub(r"\s+", "_", name)[:120])
    return result


def jobs(arguments, environment, cores):
    head = own(arguments)
    value = None
    i = 0
    while i < len(head):
        a = head[i]
        if a in ("-j", "--jobs"):
            value = head[i + 1] if i + 1 < len(head) else None
            i += 1
        elif a.startswith("--jobs="):
            value = a[len("--jobs="):]
        elif re.fullmatch(r"-j\d+", a):
            value = a[2:]
        i += 1
    text = value if value is not None else environment.get("CARGO_BUILD_JOBS")
    try:
        parsed = int(text)
    except (TypeError, ValueError):
        parsed = 0
    return parsed if parsed > 0 else max(1, cores)


def cap(arguments, granted):
    result = list(arguments)
    end = len(own(arguments))

    def capped(text):
        try:
            value = int(text)
        except (TypeError, ValueError):
            value = 0
        return str(min(granted, value if value > 0 else granted))

    i = 0
    while i < end:
        a = result[i]
        if a in ("-j", "--jobs") and i + 1 < end:
            result[i + 1] = capped(result[i + 1])
            i += 1
        elif a.startswith("--jobs="):
            result[i] = "--jobs=" + capped(a[len("--jobs="):])
        elif re.fullmatch(r"-j\d+", a):
            result[i] = "-j" + capped(a[2:])
        i += 1
    return result


def toml_string(text, path):
    try:
        value = tomllib.loads(text)
    except tomllib.TOMLDecodeError:
        return None
    for key in path:
        if not isinstance(value, dict):
            return None
        value = value.get(key)
    return value if isinstance(value, str) else None


def toolchain(text, triple):
    channel = toml_string(text, ["toolchain", "channel"])
    if not channel:
        return None
    if re.search(r"-(apple|pc|unknown)-", channel):
        return channel
    if re.fullmatch(r"(nightly|beta|stable)(-\d{4}-\d{2}-\d{2})?", channel):
        return channel + "-" + triple
    return channel


def fitting(classes, megabytes):
    """The most rustc units whose worst case (the largest classes first, the typical unit for every further one) fits `megabytes`."""
    peaks, typical = classes["peaks"], classes["typical"]
    return max([1] + [count for count in range(1, 4096) if sum(peaks[:count]) + max(0, count - len(peaks)) * typical <= megabytes])


def graph_jobs(policy, row):
    classes = {(item["packageName"], item["name"], item["kind"]): item["megabytes"]
               for item in policy["unitPeakClasses"]}
    typical = policy["typicalUnitMegabytes"]
    values = [classes.get((target["packageName"], target["name"].replace("-", "_"), target["kind"]), typical)
              for target in row["targets"]]
    if not values:
        return fitting({"peaks": sorted(classes.values(), reverse=True), "typical": typical}, row["budget"])
    from itertools import accumulate
    return max(1, sum(cost <= row["budget"] for cost in accumulate(sorted(values, reverse=True))))


cases = json.load(sys.stdin)
print(json.dumps({
    "graphs": [graph_jobs(cases["policy"], row) for row in cases.get("graphs", [])],
    "memory": [fitting(cases["classes"], c["megabytes"]) for c in cases.get("memory", [])],
    "lineage": [lineage(c["arguments"]) for c in cases.get("lineage", [])],
    "jobs": [jobs(c["arguments"], c["environment"], c["cores"]) for c in cases.get("jobs", [])],
    "caps": [cap(c["arguments"], c["granted"]) for c in cases.get("caps", [])],
    "toolchains": [toolchain(c["file"], c["triple"]) for c in cases.get("toolchains", [])],
    "toolPins": [toml_string(c["source"], [*(c["table"].split(".") if c["table"] else []), c["key"]])
                 for c in cases.get("toolPins", [])],
}))
