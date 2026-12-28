import base64, json, sqlite3

outcome = json.loads(base64.b64decode("WwogIHsKICAgICJmdWxmaWxsZWQiOiAwLAogICAgInJlZnVzZWQiOiAwLAogICAgIm91dGNvbWUiOiAic3VjY2VzcyIKICB9LAogIHsKICAgICJmdWxmaWxsZWQiOiAxLAogICAgInJlZnVzZWQiOiAwLAogICAgIm91dGNvbWUiOiAic3VjY2VzcyIKICB9LAogIHsKICAgICJmdWxmaWxsZWQiOiAwLAogICAgInJlZnVzZWQiOiAyLAogICAgIm91dGNvbWUiOiAiZmFpbGVkIgogIH0sCiAgewogICAgImZ1bGZpbGxlZCI6IDIsCiAgICAicmVmdXNlZCI6IDEsCiAgICAib3V0Y29tZSI6ICJwYXJ0aWFsIgogIH0KXQo="))
progress = json.loads(base64.b64decode("WwogIHsKICAgICJwaGFzZSI6ICJ2ZXJpZnlpbmciLAogICAgImNvbXBsZXRlZCI6IDAsCiAgICAidG90YWwiOiAwLAogICAgInBlcmNlbnQiOiBudWxsCiAgfSwKICB7CiAgICAicGhhc2UiOiAidmVyaWZ5aW5nIiwKICAgICJjb21wbGV0ZWQiOiAwLAogICAgInRvdGFsIjogMTAwLAogICAgInBlcmNlbnQiOiAwCiAgfSwKICB7CiAgICAicGhhc2UiOiAiY2FjaGUiLAogICAgImNvbXBsZXRlZCI6IDY1LAogICAgInRvdGFsIjogMTAwLAogICAgInBlcmNlbnQiOiA2NQogIH0sCiAgewogICAgInBoYXNlIjogIndyaXRpbmciLAogICAgImNvbXBsZXRlZCI6IDEwMDEsCiAgICAidG90YWwiOiAxMDI0LAogICAgInBlcmNlbnQiOiA5NQogIH0sCiAgewogICAgInBoYXNlIjogIndyaXRpbmciLAogICAgImNvbXBsZXRlZCI6IDUxMiwKICAgICJ0b3RhbCI6IDEwMjQsCiAgICAicGVyY2VudCI6IDUwCiAgfSwKICB7CiAgICAicGhhc2UiOiAid3JpdGluZyIsCiAgICAiY29tcGxldGVkIjogNDA5NiwKICAgICJ0b3RhbCI6IDQwOTYsCiAgICAicGVyY2VudCI6IDEwMAogIH0sCiAgewogICAgInBoYXNlIjogIndyaXRpbmciLAogICAgImNvbXBsZXRlZCI6IDUxMywKICAgICJ0b3RhbCI6IDUxMiwKICAgICJwZXJjZW50IjogMTAwCiAgfSwKICB7CiAgICAicGhhc2UiOiAid3JpdGluZyIsCiAgICAiY29tcGxldGVkIjogMTYzODQsCiAgICAidG90YWwiOiAxOTY2MDgsCiAgICAicGVyY2VudCI6IDUKICB9Cl0K"))
db = sqlite3.connect(":memory:")
for row in outcome:
    assert set(row) == {"fulfilled", "refused", "outcome"}
    assert type(row["fulfilled"]) is int and row["fulfilled"] >= 0
    assert type(row["refused"]) is int and row["refused"] >= 0
    expected = db.execute("select case when ? = 0 then 'success' when ? = 0 then 'failed' else 'partial' end", (row["refused"], row["fulfilled"])).fetchone()[0]
    assert row["outcome"] == expected
assert len(outcome) == 4 and {(x["fulfilled"] == 0, x["refused"] == 0) for x in outcome} == {(True,True),(False,True),(True,False),(False,False)}
for row in progress:
    assert set(row) == {"phase", "completed", "total", "percent"}
    assert row["phase"] in ("verifying", "cache", "writing")
    assert all(type(row[k]) is int and 0 <= row[k] < 2**64 for k in ("completed", "total"))
    assert row["percent"] is None or type(row["percent"]) is int and 0 <= row["percent"] <= 100
    expected = db.execute("select case when ? = 0 then null else cast(min(?, ?) * 20 / ? as integer) * 5 end", (row["total"],row["completed"],row["total"],row["total"])).fetchone()[0]
    assert row["percent"] == expected
assert len(progress) == 8 and {r["phase"] for r in progress} == {"verifying", "cache", "writing"}
assert any(r["total"] == 0 and r["percent"] is None for r in progress)
assert any(r["completed"] > r["total"] and r["percent"] == 100 for r in progress)
print("PASS: 4 outcome cases, 8 staging cases; all fields and independently computed SQLite results")
