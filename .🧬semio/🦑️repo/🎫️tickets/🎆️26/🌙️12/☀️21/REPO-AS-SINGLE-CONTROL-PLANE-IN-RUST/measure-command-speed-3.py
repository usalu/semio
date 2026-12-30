"""⏱️ Times every native read command of the installed `repo`: first output, total, CPU, peak memory and profile phases. About a minute. Usage: python3 measure-command-speed-3.py [name-filter...]"""
import json, os, select, signal, statistics, subprocess, sys, time

TICKET = os.path.dirname(os.path.abspath(__file__))
ROOT = TICKET
while not os.path.exists(os.path.join(ROOT, "CLAUDE.md")):
    ROOT = os.path.dirname(ROOT)
OUT = os.path.join(TICKET, "🗑️generated", "command-speed-3")
RUNS, BUDGET, LIMIT = 5, 2.0, 8.0

def last_run():
    names = sorted(os.listdir(os.path.join(ROOT, ".cache/f/runs")))
    return names[-1].removesuffix(".json") if names else "none"

COMMANDS = [
    "--version", "--help", "run --help", "ticket --help", "tools list", "cache status", "capacity status", "leases status",
    "session list", "session status", "claim list", "claim who CLAUDE.md", "serve status", "serve list", "scheduler status",
    "service host status", "remote-execution status", "remote-cache status", "fleet status", "fleet why-not-ready", "doctor",
    "preflight", "tools verify", "land status", "limits CLAUDE.md", "bench list", "incremental list", "concurrency list",
    "conformance list", "run-record show " + last_run(), "show projects", "graph",
    "ticket list", "goal list", "goal tree", "blocker list", "todo list", "statute list", "contributor list",
    "checkpoint list", "draft list", "interaction list", "definition list", "technology list", "folder list", "file list",
    "section list CLAUDE.md", "replica status --local", "auth status", "entity-emojis", "tree goal", "search replica", "query replica",
]

def run(words):
    env = dict(os.environ, SEMIO_REPO_PROFILE="1", SEMIO_REPO_SELF_REINSTALL="off", CARGO_NET_OFFLINE="true")
    start = time.monotonic()
    child = subprocess.Popen(["repo", *words], cwd=ROOT, env=env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE, start_new_session=True)
    first, out, err, live = None, b"", b"", [child.stdout, child.stderr]
    timed_out = False
    while live:
        ready = select.select(live, [], [], max(0.0, start + LIMIT - time.monotonic()))[0]
        if not ready and time.monotonic() >= start + LIMIT:
            timed_out = True
            os.killpg(child.pid, signal.SIGINT)
            if not select.select(live, [], [], 2)[0]:
                os.killpg(child.pid, signal.SIGKILL)
            break
        for stream in ready:
            data = os.read(stream.fileno(), 65536)
            if not data:
                live.remove(stream)
                continue
            first = first if first is not None else time.monotonic() - start
            if stream is child.stdout:
                out += data
            else:
                err += data
    _, status, usage = os.wait4(child.pid, 0)
    child.returncode = os.waitstatus_to_exitcode(status)
    total = time.monotonic() - start
    text = err.decode("utf-8", "replace")
    profile = text[text.find("#repo-profile"):] if "#repo-profile" in text else ""
    return {"total": total * 1000, "first": None if first is None else first * 1000, "exit": child.returncode, "timeout": timed_out,
            "cpu": (usage.ru_utime + usage.ru_stime) * 1000, "rss": usage.ru_maxrss / (1 << 20), "bytes": len(out), "profile": profile,
            "stderr": text[: text.find("#repo-profile")] if profile else text, "stdout": out[:600].decode("utf-8", "replace")}

def main():
    os.makedirs(OUT, exist_ok=True)
    wanted = sys.argv[1:]
    print(f"load before {os.getloadavg()}")
    print(f"{'command':34} {'n':>2} {'min':>7} {'median':>7} {'first':>7} {'cpu':>6} {'MB':>5} exit")
    rows = []
    for command in COMMANDS:
        if wanted and not any(word in command for word in wanted):
            continue
        samples, spent = [], 0.0
        while len(samples) < RUNS and (spent < BUDGET or len(samples) < 2):
            samples.append(run(command.split()))
            spent += samples[-1]["total"] / 1000
            if samples[-1]["timeout"]:
                break
        totals = [s["total"] for s in samples]
        firsts = [s["first"] for s in samples if s["first"] is not None]
        mark = "TIMEOUT" if samples[-1]["timeout"] else str(samples[-1]["exit"])
        print(f"{command[:34]:34} {len(samples):2} {min(totals):7.0f} {statistics.median(totals):7.0f} {statistics.median(firsts) if firsts else -1:7.0f} "
              f"{statistics.median(s['cpu'] for s in samples):6.0f} {max(s['rss'] for s in samples):5.0f} {mark}", flush=True)
        rows.append({"command": command, "samples": samples})
    print(f"load after {os.getloadavg()}")
    with open(os.path.join(OUT, "reads.json"), "w") as handle:
        json.dump(rows, handle, ensure_ascii=False, indent=1)

main()
