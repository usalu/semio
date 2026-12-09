"""🧮️ Independent oracle of the unborn reservation naming: replays the language-agnostic cases in an in-memory SQLite database with its JSON functions and prints case id -> list of allocation ids. It shares no code with the TypeScript or Rust implementation."""
import json, sqlite3, sys

fixture = json.load(open(sys.argv[1]))
db = sqlite3.connect(":memory:")
answers = {}
for case in fixture["cases"]:
    text = json.dumps(case["request"])
    rows = db.execute(
        "select json_extract(value,'$.id') from json_each(?,'$.state.allocations') "
        "where json_extract(?,'$.childPresent')=0 and json_extract(value,'$.phase')='reserved' "
        "and json_extract(value,'$.kind')='compiler-state' and json_extract(value,'$.funding') is null "
        "and json_extract(value,'$.child.directory')=json_extract(?,'$.directory') "
        "and json_extract(value,'$.child.allocation')=json_extract(value,'$.id')",
        (text, text, text),
    ).fetchall()
    answers[case["id"]] = [row[0] for row in rows]
print(json.dumps(answers, sort_keys=True))
