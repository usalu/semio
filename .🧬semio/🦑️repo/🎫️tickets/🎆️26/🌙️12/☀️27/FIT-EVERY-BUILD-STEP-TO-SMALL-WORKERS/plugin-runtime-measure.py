"""📏️ measure.py: peak memory and largest generic items of `semio-os-mcp-plugin-runtime`, one variant after another.

Usage: python3 -I measure.py [variant ...]      (default: all four; one machine, one run, nothing else heavy on it)

First the normal build (dependencies and the crate, not measured), then `cargo rustc` of this crate only, once per variant,
through `repo cargo --store=shared --offload=never ... --locked`. Every variant writes its mono stats to a folder of its own;
that path is a compiler argument and so part of the unit cache key: no variant has the key of the normal build.
The compiler is found in `ps` by the ASCII tail of that path (`ps` may escape other letters). `compiled: false` in a line means
it was not seen: that line measures nothing. A variant ends when its processes pass 14 GB or free memory falls below 6 GB. Nothing starts below 30 GB free disk or 6 GB free memory.
`rss` from `ps` leaves compressed memory out: on a Mac under pressure the peak is a lower bound."""
import json, os, signal, shutil, subprocess, sys, threading, time

REPO = "/Users/ueli/Documents/semio"
OUT = os.path.join(REPO, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/🗑️generated",
                   "plugin-runtime-measure-" + time.strftime("%m%d-%H%M%S"))
PACKAGE, CRATE = "semio-os-mcp-plugin-runtime", "semio_os_mcp_plugin_runtime"
VARIANTS = {"baseline": [], "codegen-units-64": ["-Ccodegen-units=64"], "one-thread": ["-Zthreads=1"], "lto-off": ["-Clto=off"]}
GIGABYTE = 1024 ** 3
LIMIT_BYTES, MEMORY_FLOOR, DISK_FLOOR = 14 * GIGABYTE, 6 * GIGABYTE, 30 * GIGABYTE


def free_memory():
    """🧠️ Bytes the system can hand out without swapping."""
    if sys.platform == "darwin":
        text = subprocess.run(["vm_stat"], capture_output=True, text=True).stdout.splitlines()
        page = int(text[0].split("page size of")[1].split()[0])
        pages = {line.split(":")[0]: int(line.split(":")[1].strip().rstrip(".")) for line in text[1:] if ":" in line}
        return page * sum(pages.get("Pages " + name, 0) for name in ("free", "inactive", "speculative", "purgeable"))
    with open("/proc/meminfo") as handle:
        return next(int(line.split()[1]) * 1024 for line in handle if line.startswith("MemAvailable:"))


def refusal():
    if shutil.disk_usage(REPO).free < DISK_FLOOR:
        return "less than 30 GB free disk"
    if free_memory() < MEMORY_FLOOR:
        return "less than 6 GB free memory"
    return None


def processes():
    text = subprocess.run(["ps", "-axww", "-o", "pid=,pgid=,rss=,command="], capture_output=True, text=True, errors="replace").stdout
    for line in text.splitlines():
        parts = line.split(None, 3)
        if len(parts) == 4:
            yield int(parts[0]), int(parts[1]), int(parts[2]) * 1024, parts[3]


def run(command, log, marker, seconds):
    """🏃️ Runs `command`; returns exit, why it was ended, and what the compiler of our crate (found by `marker`) held."""
    result = {"exit": None, "ended": None, "compiled": False, "peak_mb": 0, "group_peak_mb": 0, "seconds": 0, "threads": None}
    environment = dict(os.environ, SEMIO_REPO_SELF_REINSTALL="off")
    with open(log, "wb") as handle:
        child = subprocess.Popen(command, cwd=REPO, env=environment, stdout=handle, stderr=subprocess.STDOUT, start_new_session=True)
    began, first, last, compilers = time.time(), None, None, set()

    def end(reason):
        result["ended"] = reason
        for number in (signal.SIGTERM, signal.SIGKILL):
            try:
                os.killpg(child.pid, number)
            except (ProcessLookupError, PermissionError):
                pass
            for pid, _, _, text in processes():
                if pid in compilers and marker and marker in text:
                    os.kill(pid, number)
            time.sleep(1)

    for number in (signal.SIGTERM, signal.SIGINT, signal.SIGHUP):
        signal.signal(number, lambda *_: (end("stopped from outside"), sys.exit(143)))
    while child.poll() is None:
        total = group = 0
        for pid, pgid, rss, text in processes():
            ours = marker is not None and marker in text and "--crate-name " + CRATE in text and "rustc" in text.split()[0]
            if ours:
                compilers.add(pid)
                first, last = first or time.time(), time.time()
                result["compiled"] = True
                result["peak_mb"] = max(result["peak_mb"], rss >> 20)
                threads = [word.split("threads=")[1] for word in text.split() if "threads=" in word]
                result["threads"] = threads[-1] if threads else None
            if pgid == child.pid or ours:
                total += rss
            group += rss if pgid == child.pid else 0
        result["group_peak_mb"] = max(result["group_peak_mb"], group >> 20)
        if total > LIMIT_BYTES:
            end("processes passed 14 GB")
        elif free_memory() < MEMORY_FLOOR:
            end("free memory below 6 GB")
        elif time.time() - began > seconds:
            end("longer than %d s" % seconds)
        time.sleep(0.5)
    result["exit"] = child.returncode
    result["seconds"] = round((last - first) if first else (time.time() - began), 1)
    return result


def largest_items(folder):
    """🔝️ The 20 generic items with the largest estimate in the mono stats of our crate."""
    for name in os.listdir(folder) if os.path.isdir(folder) else []:
        if name.endswith(".json") and CRATE in name:
            with open(os.path.join(folder, name), encoding="utf-8") as handle:
                rows = json.load(handle)
            weight = lambda row: row.get("total_estimate", row.get("instantiation_count", 0) * row.get("size_estimate", 0))
            return [{"name": row.get("name", "")[:200], "instances": row.get("instantiation_count"), "estimate": weight(row)}
                    for row in sorted(rows, key=weight, reverse=True)[:20]]
    return None


def largest_pass(log):
    """⏱️ The `-Ztime-passes` line with the highest resident memory after the pass."""
    best = (0, None)
    with open(log, encoding="utf-8", errors="replace") as handle:
        for line in handle:
            if line.startswith("time:") and "rss:" in line:
                try:
                    after = int(line.split("->")[1].split("MB")[0])
                except (IndexError, ValueError):
                    continue
                if after > best[0]:
                    best = (after, line.strip()[:200])
    return best[1]


def main():
    names = sys.argv[1:] or list(VARIANTS)
    if any(name not in VARIANTS for name in names):
        sys.exit("variants: " + ", ".join(VARIANTS))
    if refusal():
        sys.exit("not started: " + refusal())
    os.makedirs(OUT, exist_ok=True)
    cargo = ["repo", "cargo", "--store=shared", "--offload=never", "--configuration=prototype", "--"]
    print("dependencies ...", flush=True)
    first = run(cargo + ["build", "--locked", "-p", PACKAGE], os.path.join(OUT, "dependencies.log"), "--crate-name " + CRATE, 5400)
    print(json.dumps({"variant": "dependencies", **first}), flush=True)
    if first["exit"] != 0:
        sys.exit("the normal build did not succeed, no variant started; see " + OUT)
    for name in names:
        if refusal():
            print(json.dumps({"variant": name, "ended": "not started: " + refusal()}), flush=True)
            break
        stats, log = os.path.join(OUT, name), os.path.join(OUT, name + ".log")
        os.makedirs(stats)
        extra = ["-Zdump-mono-stats=" + stats, "-Zdump-mono-stats-format=json", "-Ztime-passes"] + VARIANTS[name]
        print(name + " ...", flush=True)
        result = run(cargo + ["rustc", "--locked", "-p", PACKAGE, "--lib", "--"] + extra, log, os.path.basename(OUT) + "/" + name, 1800)
        line = {"variant": name, **result, "highest_pass": largest_pass(log), "largest": largest_items(stats)}
        with open(os.path.join(OUT, "results.jsonl"), "a", encoding="utf-8") as handle:
            handle.write(json.dumps(line, ensure_ascii=False) + "\n")
        print(json.dumps(line, ensure_ascii=False), flush=True)
    print("results: " + os.path.join(OUT, "results.jsonl"))


if __name__ == "__main__":
    main()
