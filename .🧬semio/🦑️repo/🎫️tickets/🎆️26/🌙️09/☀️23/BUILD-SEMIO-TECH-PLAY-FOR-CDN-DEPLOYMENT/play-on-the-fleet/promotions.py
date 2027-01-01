"""🕰️ Notes each change of the promoted tool of the named machines (promotedAtMs and digest) with the time it was seen, so that a job can be told to have begun before or after. Usage: python3 -I promotions.py <output.jsonl> <hours> <machine>…"""
import json, sys, time

out, end, seen = sys.argv[1], time.time() + 3600 * float(sys.argv[2]), {}
while time.time() < end:
    for machine in sys.argv[3:]:
        try:
            row = json.load(open(f"/Users/Shared/semio-store/v1/origins/{machine}/promoted.json"))
        except (OSError, ValueError):
            continue
        now = (row["promotedAtMs"], row["digest"])
        if seen.get(machine) != now:
            seen[machine] = now
            with open(out, "a", encoding="utf8") as file:
                file.write(json.dumps({"machine": machine, "promoted": time.strftime("%H:%M:%S", time.localtime(now[0] / 1000)), "digest": now[1][:16], "seen": time.strftime("%H:%M:%S")}) + "\n")
    time.sleep(10)
