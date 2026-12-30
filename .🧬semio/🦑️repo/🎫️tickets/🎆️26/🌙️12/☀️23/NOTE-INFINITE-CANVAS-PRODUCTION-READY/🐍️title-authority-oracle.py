import json
from pathlib import Path

fixture = json.loads((Path(__file__).parent / "🧫️title-authority.json").read_text())
keys = ("plugin", "app", "session", "runtime", "client", "document", "epoch", "space", "scopeDocument", "activation", "verifiedSurface", "window", "storeEpoch", "revision")

def mount(row):
    h, r = row["head"], row["receipt"]
    return r["instance"] == 0 and all(r[k] == h[k] for k in ("client", "space", "activation", "verifiedSurface")) and r["document"] == h["scopeDocument"] and r["revision"] == h["mountRevision"]

def select(row):
    shown, head = row["shown"], row["head"]
    matches = [a for a in shown["attachments"] if all(a[k] == shown["program"][k] for k in ("plugin", "app", "session"))] if shown["active"] else []
    if len(matches) != 1:
        return "page", ""
    attachment = matches[0]
    catalog = [c for c in shown["catalog"] if c["document"] == attachment["document"]]
    if len(catalog) != 1:
        return "page", ""
    candidates = []
    if head["active"] and head["workerCurrent"] and mount(row) and all(head[k] == attachment[k] for k in ("plugin", "app", "session", "runtime", "client", "document", "epoch")):
        for pub in row["publications"]:
            if all(pub["stamp"][k] == head[k] for k in keys) and len(pub["authorities"]) == 1 and pub["surface"] == pub["authorities"][0]:
                candidates.append(pub)
    if len(candidates) == 1:
        return "snapshot", candidates[0]["title"]
    return "catalog", catalog[0]["name"]

for row in fixture["cases"]:
    source, name = select(row)
    expected = row["expected"]
    actual = {"mount": mount(row), "source": source, "name": name, "page": (name + " · Note") if name else "Note"}
    if actual != expected:
        raise AssertionError(f"{row['id']}: {actual!r} != {expected!r}")
print(f"{len(fixture['cases'])} proposed title cases agree")
