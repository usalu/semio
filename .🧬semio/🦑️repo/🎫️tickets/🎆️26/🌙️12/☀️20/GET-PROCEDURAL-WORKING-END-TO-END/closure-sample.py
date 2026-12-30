"""🔬️ Runs one command and records every 20 s the process tree below it: state, CPU time and its growth, open files outside the system folders, and a short `sample` of the busiest process; started processes that left the tree but name the closure test are listed too.

Usage: python3 closure-sample.py <output file> <command...>
"""
import os, re, subprocess, sys, time

out = open(sys.argv[1], "w", encoding="utf8")
root = subprocess.Popen(sys.argv[2:])
known, previous, started = set(), {}, time.time()


def seconds(text):
    parts = [float(part) for part in re.split("[:-]", text)]
    return sum(part * 60 ** index for index, part in enumerate(reversed(parts)))


def shell(command, limit=20):
    try:
        return subprocess.run(command, capture_output=True, text=True, errors="replace", timeout=limit).stdout
    except (subprocess.TimeoutExpired, OSError) as error:
        return f"({command[0]}: {error})"


while root.poll() is None:
    time.sleep(20)
    rows = {}
    for line in shell(["ps", "-axww", "-o", "pid=,ppid=,stat=,time=,rss=,etime=,command="]).splitlines():
        fields = line.split(None, 6)
        if len(fields) == 7:
            rows[int(fields[0])] = fields
    tree = {root.pid} | {pid for pid in known if pid in rows}
    while True:
        more = {pid for pid, row in rows.items() if int(row[1]) in tree and pid not in tree}
        if not more:
            break
        tree |= more
    known |= tree
    tree |= {pid for pid, row in rows.items() if "closure" in row[6] and "closure-sample" not in row[6] and "grep" not in row[6]}
    print(f"\n=== t+{time.time() - started:.0f}s {time.strftime('%T')} processes {len(tree)}", file=out)
    growth = {}
    for pid in sorted(tree):
        if pid not in rows:
            continue
        _, parent, state, used, resident, age, command = rows[pid]
        growth[pid] = seconds(used) - previous.get(pid, 0)
        previous[pid] = seconds(used)
        print(f"{pid} <{parent} {state} cpu {used} (+{growth[pid]:.1f}) rss {int(resident) // 1024}M age {age} | {command[:400]}", file=out)
    files = set()
    for line in shell(["lsof", "-n", "-P", "-p", ",".join(str(pid) for pid in tree if pid in rows)]).splitlines()[1:]:
        fields = line.split(None, 8)
        if len(fields) == 9 and fields[4] in ("REG", "DIR", "FIFO", "unix", "IPv4", "IPv6") and not re.match(r"/(System|usr|Library|dev|private/var/db)", fields[8]) and ".dylib" not in fields[8]:
            files.add(f"{fields[1]} {fields[3]} {fields[4]} {fields[8][-200:]}")
    print("-- open files", len(files), file=out)
    print("\n".join(sorted(files)[:60]), file=out)
    if growth:
        busiest = max(growth, key=growth.get)
        print(f"-- sample of {busiest} (+{growth[busiest]:.1f} s CPU)", file=out)
        text = shell(["sample", str(busiest), "2", "-mayDie"], 40)
        head = text.find("Call graph:")
        tail = text.find("Sort by top of stack")
        print(text[head:head + 2500] if head >= 0 else text[-1500:], file=out)
        print(text[tail:tail + 1200] if tail >= 0 else "", file=out)
    print("-- images", " ".join(re.findall(r"image-path\s*: (.*)", shell(["hdiutil", "info"]))[-6:]), file=out)
    out.flush()
print(f"\n=== exit {root.returncode} after {time.time() - started:.0f}s", file=out)
