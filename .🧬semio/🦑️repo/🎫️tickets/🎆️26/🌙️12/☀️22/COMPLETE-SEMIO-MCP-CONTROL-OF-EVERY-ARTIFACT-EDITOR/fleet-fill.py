"""🧩️ Fills the machines that serve with the freeze rows of batch-3.json: python3 fleet-fill.py <lanes> <row[,row]> … Rows joined by a comma are a pair: the second prefers the machine that ran the first. FLEET_AFTER passes through to fleet-try.py."""
import os, queue, re, subprocess, sys, threading, time

T = os.path.dirname(os.path.abspath(__file__))
ALL = os.environ.get("FLEET_ALL", "g1-m20 g1-m21 g1-m22 g1-m02 g1-m16 g1-m17 g1-m15 g1-m11 g1-m18 g1-m07").split()
units = queue.Queue()
for unit in sys.argv[2:]:
    units.put(unit.split(","))


def ran(row, start):
    with open(T + "/🗑️generated/editors/night-checks.txt", encoding="utf8") as source:
        lines = source.read().splitlines()[start:]
    return next((re.search(r"on (g1-m\d+)", line) for line in lines if f"batch {row}:" in line), None)


def lane(number):
    while True:
        try:
            unit = units.get_nowait()
        except queue.Empty:
            return
        first = None
        for row in unit:
            home = ([first] if first else []) + [name for name in ALL[number:] + ALL[:number] if name != first]
            start = len(open(T + "/🗑️generated/editors/night-checks.txt", encoding="utf8").read().splitlines())
            subprocess.run([sys.executable, T + "/fleet-row.py", row], env={**os.environ, "FLEET_MINUTES": "240", "FLEET_HOME": " ".join(home)})
            found = ran(row, start)
            first = found.group(1) if found else None
            print(time.strftime("%T"), row, "ran on " + first if first else "no result line", flush=True)


lanes = [threading.Thread(target=lane, args=(number,)) for number in range(int(sys.argv[1]))]
for each in lanes:
    each.start()
for each in lanes:
    each.join()
