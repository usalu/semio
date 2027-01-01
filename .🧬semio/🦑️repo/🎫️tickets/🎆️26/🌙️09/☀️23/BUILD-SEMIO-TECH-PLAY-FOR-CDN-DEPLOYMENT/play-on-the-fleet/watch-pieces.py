"""👀 Waits until <n> more pieces of play have ended, or one ended with an error, or the time is over; then prints them. One process, looks every <every> seconds, starts no other program. Usage: python3 -I watch-pieces.py <pool-taken.jsonl> <seconds> <n> [<every>, default 180]"""
import json, os, sys, time

path, seconds, number = sys.argv[1], float(sys.argv[2]), int(sys.argv[3])
every = float(sys.argv[4]) if len(sys.argv) > 4 else 180
at, end, ended = os.path.getsize(path), time.time() + seconds, []
while time.time() < end and len(ended) < number and all(row.get("exit") == 0 for row in ended):
    time.sleep(min(every, max(0, end - time.time())))
    with open(path, "rb") as file:
        file.seek(at)
        fresh = file.read()
    cut = fresh.rfind(b"\n") + 1
    at += cut
    ended += [row for row in map(json.loads, filter(None, fresh[:cut].split(b"\n"))) if row["id"].startswith("play-") and row["state"] == "done"]
print(time.strftime("%F %T"), len(ended), "ended")
for row in ended:
    print(row["id"], row["by"], "exit", row.get("exit"), row.get("seconds"), "s")
