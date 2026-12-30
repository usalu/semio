import json
from pathlib import Path

cases = json.loads(Path(__file__).with_name("compare-fence-vectors.json").read_text())["cases"]
for case in cases:
    current, revision, operations, published, closed = {}, {}, {}, [], []
    for event in case["events"]:
        kind, pane, *args = event
        if kind == "start":
            gen, rev = args
            if pane in current:
                operations[(pane, current[pane])]["live"] = False
            current[pane], revision[pane] = gen, rev
            operations[(pane, gen)] = {"live": True, "ready": False, "progress": 0}
        elif kind == "edit":
            revision[pane] = args[0]
        else:
            gen, *rest = args
            key, label = (pane, gen), f"{pane}:{gen}"
            op = operations[key]
            if kind == "cancel":
                op["live"] = False
            elif kind == "progress":
                if current[pane] == gen and op["live"]:
                    assert rest[0] >= op["progress"]
                    op["progress"] = rest[0]
            elif kind == "complete":
                op["ready"] = op["live"] and current[pane] == gen and revision[pane] == rest[0]
            elif kind == "deliver":
                if op["live"] and op["ready"] and current[pane] == gen and revision[pane] == rest[0]:
                    published.append(label)
                    op["live"] = False
            elif kind == "close":
                assert label not in closed
                closed.append(label)
            else:
                raise ValueError(kind)
    assert published == case["published"], (case["name"], published)
    assert closed == case["closed"], (case["name"], closed)
print(f"{len(cases)} compare fence vectors passed")
