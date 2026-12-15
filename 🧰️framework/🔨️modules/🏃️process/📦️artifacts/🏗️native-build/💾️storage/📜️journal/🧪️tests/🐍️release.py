"""🕊️ Independent oracle of the closed persistent-state-released journal event: loads the held allocations of every case into an in-memory SQLite ledger and prints, per case name, whether the event is accepted. It shares no code with the TypeScript or Rust projection."""
import json, re, sqlite3, sys

MAXIMUM = 9007199254740991
EVENT = {"type", "expectedSequence", "allocation", "destinationSha256"}
ALLOCATION = {"id", "owner", "kind", "bytes", "phase"}
answers = {}
for case in json.load(open(sys.argv[1])):
    event, state = case["event"], case["state"]
    allocation = event.get("allocation", {})
    closed = (
        set(event) == EVENT and event["type"] == "persistent-state-released"
        and isinstance(event["expectedSequence"], int) and 0 <= event["expectedSequence"] <= MAXIMUM
        and isinstance(event["destinationSha256"], str) and re.fullmatch(r"[a-f0-9]{64}", event["destinationSha256"]) is not None
        and set(allocation) == ALLOCATION
    )
    db = sqlite3.connect(":memory:")
    db.execute("CREATE TABLE held(id TEXT, owner TEXT, kind TEXT, bytes INTEGER, phase TEXT)")
    for row in state["allocations"]:
        db.execute("INSERT INTO held VALUES(?,?,?,?,?)", [row["id"], row["owner"], row["kind"], row["bytes"], row["phase"]])
    childless = all("child" not in row and "funding" not in row for row in state["allocations"] if row["id"] == allocation.get("id"))
    matched = closed and db.execute(
        "SELECT count(*) FROM held WHERE id=? AND owner=? AND kind=? AND bytes=? AND phase=? AND kind='persistent-state' AND phase='committed'",
        [allocation["id"], allocation["owner"], allocation["kind"], allocation["bytes"], allocation["phase"]],
    ).fetchone()[0] == 1
    answers[case["name"]] = bool(matched and childless and state["sequence"] < MAXIMUM and event["expectedSequence"] == state["sequence"])
print(json.dumps(answers, sort_keys=True))
