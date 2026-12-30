"""🧮️ Independent SQLite transaction model for static generations and browser pins."""
import json
import sqlite3
import sys

fixture = json.load(sys.stdin)
outputs = []
for scenario in fixture["cases"]:
    db = sqlite3.connect(":memory:")
    db.executescript("""
      CREATE TABLE candidate(id TEXT PRIMARY KEY);
      CREATE TABLE release(id TEXT PRIMARY KEY);
      CREATE TABLE expected(id TEXT, path TEXT, value TEXT, PRIMARY KEY(id,path));
      CREATE TABLE cached(id TEXT, path TEXT, value TEXT, PRIMARY KEY(id,path));
      CREATE TABLE pin(client TEXT PRIMARY KEY, id TEXT);
      CREATE TABLE current(id TEXT);
    """)
    def complete(gen):
        if not db.execute("SELECT 1 FROM release WHERE id=?", (gen,)).fetchone():
            return False
        return not db.execute("""SELECT 1 FROM expected e LEFT JOIN cached c USING(id,path)
                                 WHERE e.id=? AND (c.value IS NULL OR c.value!=e.value) LIMIT 1""", (gen,)).fetchone()
    observed = []
    for item in scenario["steps"]:
        op, args = item["op"], item["args"]
        value = None
        if op == "begin":
            gen = args[0]
            if not db.execute("SELECT 1 FROM release WHERE id=? UNION SELECT 1 FROM candidate WHERE id=?", (gen, gen)).fetchone():
                db.execute("INSERT INTO candidate VALUES (?)", (gen,))
                for path, body in fixture["releases"][gen].items():
                    db.execute("INSERT OR REPLACE INTO expected VALUES (?,?,?)", (gen, path, body))
                value = True
            else:
                value = False
        elif op == "stage":
            gen, path = args
            if db.execute("SELECT 1 FROM candidate WHERE id=?", (gen,)).fetchone() and path in fixture["releases"][gen]:
                db.execute("INSERT OR REPLACE INTO cached VALUES (?,?,?)", (gen, path, fixture["releases"][gen][path]))
                value = True
            else:
                value = False
        elif op in ("commit", "crash"):
            gen = args[0]
            missing = db.execute("""SELECT 1 FROM expected e LEFT JOIN cached c USING(id,path)
                                    WHERE e.id=? AND (c.value IS NULL OR c.value!=e.value) LIMIT 1""", (gen,)).fetchone()
            can = db.execute("SELECT 1 FROM candidate WHERE id=?", (gen,)).fetchone() and not missing
            if can and (op != "crash" or args[1] == "after-publish"):
                with db:
                    db.execute("INSERT INTO release VALUES (?)", (gen,))
                    db.execute("DELETE FROM candidate WHERE id=?", (gen,))
                    db.execute("DELETE FROM current")
                    db.execute("INSERT INTO current VALUES (?)", (gen,))
            value = bool(can and op == "commit")
        elif op == "cancel":
            gen = args[0]
            found = db.execute("DELETE FROM candidate WHERE id=?", (gen,)).rowcount > 0
            if found:
                db.execute("DELETE FROM cached WHERE id=?", (gen,))
            value = found
        elif op == "restart":
            pending = [row[0] for row in db.execute("SELECT id FROM candidate")]
            for gen in pending:
                db.execute("DELETE FROM cached WHERE id=?", (gen,))
            db.execute("DELETE FROM candidate")
            value = len(pending)
        elif op == "pin":
            client, previous, update, safe = args
            old = db.execute("SELECT id FROM pin WHERE client=?", (previous,)).fetchone() if previous else None
            current = db.execute("SELECT id FROM current").fetchone()
            if not db.execute("SELECT 1 FROM pin WHERE client=?", (client,)).fetchone() and (not previous or old) and not (old and update and not safe):
                gen = old[0] if old and not update else current[0] if current else None
                if gen and complete(gen):
                    db.execute("INSERT INTO pin VALUES (?,?)", (client, gen))
                    value = gen
        elif op == "read":
            client, path = args
            row = db.execute("SELECT id FROM pin WHERE client=?", (client,)).fetchone()
            if row and complete(row[0]):
                body = db.execute("SELECT value FROM cached WHERE id=? AND path=?", (row[0], path)).fetchone()
                value = body[0] if body else None
        elif op == "lose":
            value = db.execute("DELETE FROM cached WHERE id=? AND path=?", args).rowcount > 0
        elif op == "close":
            value = db.execute("DELETE FROM pin WHERE client=?", args).rowcount > 0
        elif op == "evict":
            gen = args[0]
            current = db.execute("SELECT id FROM current").fetchone()
            if current and current[0] != gen and not db.execute("SELECT 1 FROM pin WHERE id=?", (gen,)).fetchone():
                value = db.execute("DELETE FROM release WHERE id=?", (gen,)).rowcount > 0
                if value:
                    db.execute("DELETE FROM cached WHERE id=?", (gen,))
            else:
                value = False
        else:
            raise AssertionError(op)
        db.commit()
        assert value == item["expect"], (scenario["name"], item, value)
        observed.append(value)
    outputs.append(observed)
print(json.dumps(outputs))
