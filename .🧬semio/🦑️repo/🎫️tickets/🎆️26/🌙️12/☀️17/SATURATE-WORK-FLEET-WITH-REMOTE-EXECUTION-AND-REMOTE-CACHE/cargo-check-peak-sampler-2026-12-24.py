"""📈 Runs one workspace check and samples the physical footprint of its whole process tree (macOS)."""
import ctypes, glob, json, os, signal, subprocess, sys, threading, time

LIBPROC = ctypes.CDLL("/usr/lib/libproc.dylib")


class Usage(ctypes.Structure):
    _fields_ = [("uuid", ctypes.c_uint8 * 16)] + [(f"f{index}", ctypes.c_uint64) for index in range(17)]


def footprint(pid):
    usage = Usage()
    return usage.f7 if LIBPROC.proc_pid_rusage(pid, 2, ctypes.byref(usage)) == 0 else 0


def table():
    text = subprocess.run(["ps", "-A", "-o", "pid=,ppid=,comm="], capture_output=True, text=True).stdout
    rows = {}
    for line in text.splitlines():
        parts = line.split(None, 2)
        if len(parts) == 3:
            rows[int(parts[0])] = (int(parts[1]), os.path.basename(parts[2]))
    return rows


def landing():
    return subprocess.run(["pgrep", "-f", "repo [l]and [/.]"], capture_output=True).returncode == 0


def available():
    text = subprocess.run(["repo", "capacity", "status", "--language=en"], capture_output=True, text=True).stdout
    for line in text.splitlines():
        if line.startswith("[capacity]") and "MB available" in line:
            return int(line.split()[1])
    return None


def watch(state, done):
    while not done.wait(15):
        free = None if landing() else available()
        if landing():
            state["reason"] = "landing"
        elif free is not None and free < 3000:
            state["reason"] = "memory"


def grants(pids):
    found = []
    for path in glob.glob(os.path.expanduser("~/Library/Caches/semio/host-capacity/grants/*.json")):
        try:
            row = json.load(open(path))
        except Exception:
            continue
        if isinstance(row, dict) and row.get("pid") in pids and "reservedMegabytes" in row:
            found.append({key: row.get(key) for key in ("id", "operation", "jobs", "reservedMegabytes", "label")})
    return found


def main():
    workspace, mode, out = sys.argv[1], sys.argv[2], sys.argv[3]
    command = ["repo", "cargo", "--store=shared", "--configuration=prototype", "--offload=never"]
    environment = dict(os.environ)
    if mode == "cold":
        command.append("--fresh-lane")
        environment["SEMIO_UNIT_CACHE"] = "off"
    command += ["--", "check", "--keep-going", "--locked", "--lib", "--bins", "--tests", "--manifest-path", f"{workspace}/Cargo.toml"]
    log = open(out + ".log", "w")
    start = time.time()
    child = subprocess.Popen(command, cwd="/Users/ueli/Documents/semio", env=environment, stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
    seen, peak, peak_at, rows_at_peak, rustc_peak, rustc_footprint, jobs_variable, held, aborted = {child.pid}, 0, 0, [], 0, 0, None, {}, None
    state, done = {}, threading.Event()
    threading.Thread(target=watch, args=(state, done), daemon=True).start()
    while child.poll() is None:
        rows = table()
        grown = True
        while grown:
            grown = False
            for pid, (parent, _) in rows.items():
                if parent in seen and pid not in seen:
                    seen.add(pid)
                    grown = True
        live = [(pid, rows[pid][1], footprint(pid)) for pid in seen if pid in rows]
        total = sum(row[2] for row in live)
        rustc = [row for row in live if row[1] in ("rustc", "clippy-driver")]
        rustc_peak = max(rustc_peak, len(rustc))
        rustc_footprint = max([rustc_footprint] + [row[2] for row in rustc])
        if total > peak:
            peak, peak_at = total, time.time() - start
            rows_at_peak = sorted(live, key=lambda row: -row[2])[:8]
        for pid, name, _ in live:
            if jobs_variable is None and name == "cargo":
                text = subprocess.run(["ps", "eww", "-o", "command=", "-p", str(pid)], capture_output=True, text=True).stdout
                words = [word for word in text.split() if word.startswith("CARGO_BUILD_JOBS=") or word.startswith("-j") or word.startswith("--jobs")]
                jobs_variable = words or None
        for row in grants(seen):
            previous = held.get(row["id"])
            if previous is None or row["reservedMegabytes"] > previous["reservedMegabytes"]:
                held[row["id"]] = row
        if state:
            aborted = state["reason"]
            os.killpg(child.pid, signal.SIGINT)
            break
        time.sleep(0.1)
    done.set()
    try:
        status = child.wait(120)
    except subprocess.TimeoutExpired:
        os.killpg(child.pid, signal.SIGKILL)
        status = child.wait()
    text = open(out + ".log", errors="replace").read()
    result = {
        "workspace": workspace, "mode": mode, "status": status, "aborted": aborted, "seconds": round(time.time() - start, 1),
        "peakMegabytes": round(peak / 1048576), "peakAtSeconds": round(peak_at, 1),
        "atPeak": [[name, round(size / 1048576)] for _, name, size in rows_at_peak],
        "rustcConcurrentPeak": rustc_peak, "rustcLargestMegabytes": round(rustc_footprint / 1048576),
        "cargoJobs": jobs_variable, "grants": list(held.values()),
        "checkedLines": sum(1 for line in text.splitlines() if line.lstrip().startswith(("Checking", "Compiling"))),
        "tail": text.splitlines()[-4:],
    }
    json.dump(result, open(out + ".json", "w"), indent=1, ensure_ascii=False)
    print(json.dumps(result, ensure_ascii=False))


if __name__ == "__main__":
    main()
