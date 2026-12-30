"""🚧 Read only: writes `marks.md`, the end of every mark that keeps a machine or a class closed for jobs, soonest first, and says which of them end within the hours given (default 12); the short marks of a trial window are not named."""
import json, os, sys, time

rows = sorted(json.load(open(".cache/f/sidecars/build-scheduler.drain.json"))["rows"], key=lambda row: row["untilMs"])
now, hours = time.time() * 1000, float(sys.argv[1]) if len(sys.argv) > 1 else 12
shown = lambda ms: time.strftime("%d %b %H:%M", time.localtime(ms / 1000))
name = lambda row: str(row.get("origin"))
lines = ["# Closed machines and classes", "", f"Read {shown(now)}, local times. A mark ends by itself; the machine is open from that minute. Renew before; open a machine only on the word of the main session, by name. g1-m01 is closed by the user's own switch and stands in no mark.", "", "| Closed | Until | Why |", "|---|---|---|"]
lines += [f"| {name(row)} | {shown(row['untilMs'])}{' **ENDED**' if row['untilMs'] < now else ''} | {row.get('reason')} |" for row in rows]
open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "marks.md"), "w", encoding="utf8").write("\n".join(lines) + "\n")
print(f"ending within {hours:g} h:", [(name(row), shown(row["untilMs"])) for row in rows if row["untilMs"] < now + hours * 3600000 and not str(row.get("reason")).startswith("trial window")] or "none")
