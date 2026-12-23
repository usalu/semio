"""🚢️ Offers one `cargo check` to the free fleet workers right after each refresh of the replica cut, keeps the first that starts it and cancels the other offers. Usage: fleet-check.py <log name> <minutes> <cargo check arguments…>"""
import os, re, signal, subprocess, sys, time

ticket = os.path.dirname(os.path.abspath(__file__))
root = os.path.abspath(os.path.join(ticket, *[".."] * 7))
name, minutes, arguments = sys.argv[1], float(sys.argv[2]), sys.argv[3:]
cut = f"{root}/.cache/f/replica-cut.json"
workers = ["g1-m11", "g1-m10", "g1-m07", "g1-m14", "g1-m15", "g1-m01", "g1-m18", "g1-m02", "g1-m13", "g1-m20", "g1-m08", "g1-m22", "g1-m16", "g1-m17"]
refused = re.compile(r"no ready checkout|no live replica|infrastructure failed|No other machine|no worker could|refus", re.I)
end = time.time() + minutes * 60
turn = 0


def stop(run):
    if run.poll() is None:
        os.killpg(run.pid, signal.SIGINT)


while time.time() < end:
    seen = os.path.getmtime(cut)
    while os.path.getmtime(cut) == seen and time.time() < end:
        time.sleep(0.5)
    chosen = [workers[(turn + index) % len(workers)] for index in range(3)]
    turn += 3
    offers = {}
    for worker in chosen:
        log = f"{ticket}/🗑️generated/{name}-{worker}.log"
        offers[worker] = (log, subprocess.Popen(["repo", "--language=en", "fleet", "run", "cargo", "check", f"--on={worker}", "--seconds=3600", "--memory=1536", *arguments], cwd=root, stdout=open(log, "w"), stderr=subprocess.STDOUT, start_new_session=True))
    winner, began = None, time.time()
    while any(run.poll() is None for _, run in offers.values()):
        for worker, (log, run) in offers.items():
            text = open(log, errors="ignore").read()
            if winner is None and re.search(r"cargo check: (?!preparing|waiting)", text) and not refused.search(text):
                winner = worker
                print(time.strftime("%H:%M:%S"), worker, "accepted", flush=True)
                for other, (_, competitor) in offers.items():
                    if other != worker:
                        stop(competitor)
        if winner is None and time.time() - began > 240:
            for _, run in offers.values():
                stop(run)
        time.sleep(1)
    for worker, (log, run) in offers.items():
        lines = [line for line in open(log, errors="ignore").read().splitlines() if line.strip() and not line.startswith("Run ")]
        print(time.strftime("%H:%M:%S"), worker, "exit", run.returncode, (lines or [""])[-1][:220], flush=True)
    if winner:
        print("FINISHED", offers[winner][0], flush=True)
        break
else:
    print("NO WORKER", flush=True)
