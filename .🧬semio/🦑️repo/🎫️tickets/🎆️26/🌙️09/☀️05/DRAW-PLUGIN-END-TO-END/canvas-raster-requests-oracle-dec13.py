import sqlite3
c = sqlite3.connect(":memory:")
c.execute("create table requests (seq integer primary key, key text unique, bytes integer)")
def add(surface, layer, source, max_count, max_bytes):
    if not source.startswith("data:"): return "invalid"
    key = "canvas-image:" + surface + ":" + layer
    size = len(surface.encode()) + len(layer.encode()) + len(source.encode())
    n, total = c.execute("select count(*), coalesce(sum(bytes), 0) from requests").fetchone()
    if n >= max_count or total + size > max_bytes: return "capacity"
    try:
        c.execute("insert into requests(key, bytes) values (?, ?)", (key, size))
        return key
    except sqlite3.IntegrityError:
        return "duplicate"
assert add("s", "a", "data:a", 2, 100) == "canvas-image:s:a"
assert add("s", "a", "data:b", 2, 100) == "duplicate"
assert add("s", "b", "file:b", 2, 100) == "invalid"
assert add("s", "b", "data:b", 2, 100) == "canvas-image:s:b"
assert [row[0] for row in c.execute("select key from requests order by seq")] == ["canvas-image:s:a", "canvas-image:s:b"]
assert add("s", "c", "data:c", 2, 100) == "capacity"
c.execute("delete from requests")
assert add("s", "a", "data:a", 2, 8) == "canvas-image:s:a"
assert add("s", "b", "data:b", 2, 8) == "capacity"
print("SQLite", sqlite3.sqlite_version, "ordered request, duplicate, invalid and capacity cases passed")
