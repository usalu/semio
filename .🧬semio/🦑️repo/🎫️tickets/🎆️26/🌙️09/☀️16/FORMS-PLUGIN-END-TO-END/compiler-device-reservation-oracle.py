import json, pathlib, sqlite3

root = pathlib.Path(__file__).parent
cases = json.loads((root / "compiler-device-reservation.cases.json").read_text())
con = sqlite3.connect(":memory:")
for case in cases["cases"]:
    result = con.execute("SELECT CASE WHEN ? >= ? + ? + ? THEN \"admit\" ELSE \"wait\" END", (case["freeBytes"], case["reserveBytes"], case["otherOwedBytes"], case["ownRemainingBytes"])).fetchone()[0]
    assert result == case["expected"], (case["id"], result)
print(f"SQLite arithmetic oracle: {len(cases['cases'])} cases passed")
