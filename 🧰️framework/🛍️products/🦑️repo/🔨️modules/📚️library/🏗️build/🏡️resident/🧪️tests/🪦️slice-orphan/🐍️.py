import json
import sys

fixture = json.load(sys.stdin)["sweep"]
dead = {str(fixture["deadService"])}


def victims(table):
    children = {}
    for row in table:
        children.setdefault(row["ppid"], []).append(row["pid"])

    def below(roots):
        found, pending = set(), list(roots)
        while pending:
            pid = pending.pop()
            if pid in found:
                continue
            found.add(pid)
            pending.extend(children.get(pid, []))
        return found

    roots = [row["pid"] for row in table if row.get("token", "").split(".")[0] in dead]
    foreign = below(row["pid"] for row in table if row.get("service") is True)
    return sorted(below(roots) - foreign)


present = [row for row in fixture["table"] if row["phase"] == "before"]
creation = victims(present)
remaining = [row for row in fixture["table"] if row["pid"] not in creation]
print(json.dumps({"creation": creation, "end": victims(remaining)}))
