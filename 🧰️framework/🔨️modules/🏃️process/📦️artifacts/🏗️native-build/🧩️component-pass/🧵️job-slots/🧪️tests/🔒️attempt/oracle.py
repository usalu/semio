import json, sqlite3, sys
connection = sqlite3.connect(":memory:")
connection.execute("create table holder (id text primary key)")
results = []
for row in json.load(sys.stdin)["operations"]:
    if row["op"] == "acquire":
        acquired = connection.execute("select count(*) from holder").fetchone()[0] == 0
        if acquired:
            connection.execute("insert into holder values (?)", (row["id"],))
        results.append(acquired)
    else:
        connection.execute("delete from holder where id = ?", (row["id"],))
        results.append(None)
print(json.dumps(results))
