"""🗂️ Independent model of one remote cache index: a dictionary of values (size, sidecar or known references) replayed from the operations of each scenario; answers the entries, the bytes, the slotted values, the newest keys of each asked slot (equal times keep the order in which the entries took their sidecars) and how many reference lists name each blob. Reads the fixture document from stdin and writes one answer per scenario.
Das unabhängige Modell eines Remote-Cache-Index."""
import hashlib
import json
import sys


def digest(text):
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def replay(scenario):
    values, order = {}, 0
    for row in scenario["operations"]:
        key = row["key"]
        if row["op"] == "put":
            values.setdefault(key, {"meta": None, "refs": None})["size"] = row["size"]
        elif row["op"] == "remove":
            values.pop(key, None)
        elif row["op"] == "refs":
            if values[key]["meta"] is None:
                values[key]["refs"] = list(row["refs"])
        elif row["op"] == "meta":
            order += 1
            values[key]["meta"] = {"slot": row["slot"], "storedAt": row["storedAt"], "order": order}
            values[key]["refs"] = list(row["refs"])
    slots = []
    for ask in scenario["slots"]:
        rows = [(value["meta"]["storedAt"], value["meta"]["order"], key) for key, value in values.items() if value["meta"] is not None and value["meta"]["slot"] == ask["slot"] and key.split("/")[0] == ask["namespace"]]
        rows.sort(key=lambda row: (-row[0], row[1]))
        slots.append([key.rsplit("/", 1)[1] for _, _, key in rows[: ask["limit"]]])
    referenced = {}
    for value in values.values():
        for blob in value["refs"] or []:
            referenced[blob] = referenced.get(blob, 0) + 1
    return {"entries": len(values), "bytes": sum(value["size"] for value in values.values()), "slotted": sum(1 for value in values.values() if value["meta"] is not None), "slots": slots, "referenced": dict(sorted(referenced.items()))}


def main():
    document = json.load(sys.stdin)
    json.dump([replay(scenario) for scenario in document["scenarios"]], sys.stdout)


if __name__ == "__main__":
    main()
