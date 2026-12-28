import json
import math
import pathlib

ticket = pathlib.Path(__file__).parent
vectors = json.loads((ticket / "bim-schedule-rows.json").read_text())
assets = pathlib.Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets")
for example, folder in [("house", "🏡️house"), ("office", "🏢️office")]:
    row = vectors[example]
    snapshot = json.loads((assets / folder / "📸️snapshot.json").read_text())
    schedule = snapshot["schedules"][row["scheduleId"]]
    element = snapshot[row["collection"]][row["rowId"]]
    assert schedule["name"] == row["scheduleName"] and schedule["category"] == row["category"] and schedule["itemize"]
    assert any(column["key"] == {"Field": {"field": "Name"}} for column in schedule["columns"])
    assert element["name"] == row["rowName"] and not schedule["storeys"] and not schedule["phases"]
    if example == "house":
        line = element["axis"]["Line"]
        assert math.dist((line["start"]["x"], line["start"]["y"]), (line["end"]["x"], line["end"]["y"])) >= 1
        assert schedule["filter"] == [{"key": {"Field": {"field": "Length"}}, "op": "GreaterOrEqual", "value": "1"}]
    else:
        assert not schedule["filter"]
    print(example, row["scheduleId"], row["rowId"], row["rowName"])
