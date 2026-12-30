"""📬️ Read only: notes from every worker's own attestation how many files wait to be written in its tree, whenever the attestation is new. Usage: python3 -I worker-queues.py <output.tsv> <end HH:MM>; with only the file: the share of time and of attestations with a queue, per worker."""
import collections, json, os, re, sys, time

ORIGINS = "/Users/Shared/semio-store/v1/origins/"


def count(queue):
    held = queue if isinstance(queue, dict) else {}
    return max(int(held.get(name) or 0) for name in ("incoming", "checkout"))


if len(sys.argv) > 2:
    seen = {}
    with open(sys.argv[1], "a") as out:
        while time.strftime("%H:%M") < sys.argv[2]:
            for name in sorted(os.listdir(ORIGINS)):
                if not re.fullmatch(r"g1-m\d+", name):
                    continue
                try:
                    row = json.load(open(ORIGINS + name + "/attest.json"))
                except (OSError, ValueError):
                    continue
                if seen.get(name) != row.get("wallMs"):
                    seen[name] = row.get("wallMs")
                    out.write(f"{row['wallMs']}\t{name}\t{count(row.get('queue'))}\n")
            out.flush()
            time.sleep(20)
else:
    rows = collections.defaultdict(list)
    for line in open(sys.argv[1]):
        at, name, waiting = line.split("\t")
        rows[name].append((int(at), int(waiting)))
    for name, held in sorted(rows.items()):
        held.sort()
        spans = [(right[0] - left[0], left[1]) for left, right in zip(held, held[1:])]
        total = sum(span for span, _ in spans) or 1
        print(name, "attestations", len(held), "with a queue", sum(waiting > 0 for _, waiting in held), "| share of time", f"{100 * sum(span for span, waiting in spans if waiting) / total:.0f} %", "| largest", max(waiting for _, waiting in held))
