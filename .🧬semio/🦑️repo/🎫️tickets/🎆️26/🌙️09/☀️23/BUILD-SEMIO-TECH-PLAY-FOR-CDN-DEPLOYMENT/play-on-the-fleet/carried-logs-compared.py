"""🧮️ What carried Cargo jobs built, from their own logs: carried-logs-compared.py <first log> [<second log> ...] [--plan=<crates of the whole plan>]

Per log: crates Cargo handled, those it found fresh, those an earlier log of the list already held (same name, version, kind of target and features), Cargo's own time, the time on the worker and the new build lanes the job announced.
Cargo says "not fresh" for a crate the compiler wrapper restored from a store as well, so the count alone does not show a compilation: the seconds per crate of the second log against the first do.
With --plan= it adds how long the crates still missing take at the rate of the FIRST log; a rough figure, since crates differ and linking, describing and waiting are not in it.
"""
import json
import re
import sys


def read(path):
    crates, fresh, cargo, worker, code, lanes = {}, 0, None, None, None, []
    for line in open(path, errors="replace"):
        if line.startswith('{"reason":"compiler-artifact"'):
            row = json.loads(line)
            key = (re.sub(r"^.*[/#]", "", row["package_id"]), row["target"]["name"], tuple(row["target"]["kind"]), tuple(sorted(row["features"])))
            crates[key] = row["fresh"]
            fresh += row["fresh"]
        elif found := re.search(r"Finished .* in (?:(\d+)m )?([\d.]+)s", line):
            cargo = int(found[1] or 0) * 60 + float(found[2])
        elif found := re.search(r"cargo carried finished on (\S+) in (.+)\.$", line.strip()):
            worker = f"{found[1]} {found[2]}"
        elif found := re.search(r"building in lane (\S+) \(new\)", line):
            lanes.append(found[1])
        elif line.startswith("EXIT "):
            code = int(line.split()[1])
    return {"crates": crates, "fresh": fresh, "cargo": cargo, "worker": worker, "exit": code, "lanes": list(dict.fromkeys(lanes))}


def main():
    paths = [word for word in sys.argv[1:] if not word.startswith("--plan=")]
    plan = next((int(word[7:]) for word in sys.argv[1:] if word.startswith("--plan=")), None)
    if not paths:
        raise SystemExit(__doc__)
    seen, first = set(), None
    for path in paths:
        log = read(path)
        known = sum(key in seen for key in log["crates"])
        count = len(log["crates"])
        rate = f"{log['cargo'] / count:.2f} s per crate" if count and log["cargo"] is not None else "no rate"
        print(f"{path}\n  exit {log['exit']}, crates {count}, fresh {log['fresh']}, already in an earlier log {known}, new {count - known}\n  Cargo {log['cargo']} s ({rate}), worker {log['worker']}\n  new lanes {', '.join(log['lanes']) or 'none announced'}")
        seen |= set(log["crates"])
        if first is None and count and log["exit"] == 0 and log["cargo"] is not None:
            first = log["cargo"] / count
    if plan is not None:
        print("plan: no estimate, no green log" if first is None else f"plan: {max(0, plan - len(seen))} of {plan} crates left, about {max(0, plan - len(seen)) * first / 3600:.1f} h at {first:.2f} s per crate")


main()
