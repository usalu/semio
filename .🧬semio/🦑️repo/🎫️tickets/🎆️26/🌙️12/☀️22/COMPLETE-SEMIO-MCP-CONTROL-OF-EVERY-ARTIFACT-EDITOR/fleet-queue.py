"""🎡️ Feeds the workers of the test clones from batch-3.json: python3 fleet-queue.py <idle minutes> <row word to skip,…>

One queue per worker (HOME in fleet-row.py), rows in the order of the list, the clones of LATER after the others and one after another. Every row must pass check-rows.py. A row that no worker starts within 4 minutes gives way to the next. A row stays for this Mac when a worker cannot take its words. An unknown clone goes to a worker of the frozen line, after the others and with a line in the output. Rows and clones named in 🗑️generated/editors/fleet-hold.txt are left alone, rows of fleet-first.txt go before all others, strictly in the order of that file. A queue ends after the idle minutes without a row of its own.
"""
import json, os, subprocess, sys, threading, time

T = os.path.dirname(os.path.abspath(__file__))
source = open(T + "/fleet-row.py", encoding="utf8").read()
rows = {"__file__": T + "/fleet-row.py", "__name__": "rows"}
exec(compile(source[: source.rindex("\nmain()")], "fleet-row.py", "exec"), rows)
idle, skipped = float(sys.argv[1]) * 60, set(sys.argv[2].split(",")) if len(sys.argv) > 2 else set()


def possible(row):
    try:
        held = open(T + "/🗑️generated/editors/fleet-hold.txt", encoding="utf8").read().split()
        return row[0] not in skipped and not {row[0], row[2]} & set(held) and "--nocapture" not in rows["words"](row[4], None)[1]
    except SystemExit:
        return False


def feed(worker):
    last, tried = time.time(), {}
    while time.time() - last < idle:
        try:
            open_rows = rows["read"](rows["OPEN"], [])
        except ValueError:
            open_rows = []
        first = open(T + "/🗑️generated/editors/fleet-first.txt", encoding="utf8").read().split()
        open_rows.sort(key=lambda entry: first.index(entry[0]) - 1e12 if entry[0] in first else rows["LATER"].index(entry[2]) + 1 if entry[2] in rows["LATER"] else 0 if entry[2] in rows["HOME"] else 99)
        checked = subprocess.run([sys.executable, T + "/check-rows.py"], capture_output=True, text=True).stdout.splitlines()
        sound = {line.split()[1] for line in checked if line.startswith("ok ")}
        due = [entry for entry in open_rows if entry[0] in first][:1] or open_rows
        row = next((entry for entry in due if entry[0] in sound and rows["home"](entry[2]).split()[0] == worker and possible(entry) and (entry[0] in first or tried.get(entry[0], 0) < time.time() - 420)), None)
        if row is None:
            time.sleep(10)
            continue
        tried[row[0]] = time.time()
        subprocess.run([sys.executable, T + "/fleet-row.py", row[0]], env={**os.environ, "FLEET_MINUTES": "4"})
        last = time.time()


threads = [threading.Thread(target=feed, args=(worker,)) for worker in sorted({names.split()[0] for names in rows["HOME"].values()} | {"g1-m18"})]
for thread in threads:
    thread.start()
for thread in threads:
    thread.join()
print("no row left for the workers", time.strftime("%T"))
