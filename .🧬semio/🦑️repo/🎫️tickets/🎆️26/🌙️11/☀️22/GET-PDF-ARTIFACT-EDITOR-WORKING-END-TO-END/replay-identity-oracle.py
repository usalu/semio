"""🔎️ Checks replay identity work and cursor vectors with SQLite BLOB comparisons."""

from pathlib import Path
import hashlib
import sqlite3
import sys

query = """
WITH RECURSIVE numbers(i) AS (
    SELECT 0 UNION ALL SELECT i+1 FROM numbers WHERE i+1<64
), input(a,b,start,fuel) AS (VALUES (?,?,?,?)),
limit_term AS (SELECT min(64,fuel,length(a)-start) AS n,input.* FROM input),
mismatch AS (
    SELECT min(i) AS at FROM numbers,limit_term
    WHERE i<n AND substr(a,start+i+1,1)!=substr(b,start+i+1,1)
)
SELECT CASE WHEN fuel=0 THEN 0
            WHEN length(a)!=length(b) OR n=0 THEN 1
            ELSE coalesce(at+1,n) END,
       CASE WHEN fuel=0 OR length(a)!=length(b) THEN start
            ELSE start+coalesce(at,n) END,
       CASE WHEN fuel=0 THEN 'pending'
            WHEN length(a)!=length(b) OR at IS NOT NULL THEN 'different'
            WHEN n=length(a)-start THEN 'done' ELSE 'pending' END
FROM limit_term,mismatch
"""

database = sqlite3.connect(":memory:")
rows = Path(sys.argv[1]).read_text(encoding="utf-8").splitlines()
for row in rows:
    left, right, start, fuel, work, end, status = row.split("\t")
    actual = database.execute(
        query, (left.encode(), right.encode(), int(start), int(fuel))
    ).fetchone()
    assert actual == (int(work), int(end), status), (row, actual)
print(f"{len(rows)} replay identity vectors agree with SQLite BLOB comparisons")

digests = Path(sys.argv[2]).read_text(encoding="utf-8").splitlines()
for row in digests:
    identity, extent, expected = row.split("\t")
    domain = b"edit-id"
    value = identity.encode()
    framed = (
        b"semio.artifact.cursor.v2"
        + len(domain).to_bytes(8, "big")
        + domain
        + len(value).to_bytes(8, "big")
        + value
    )
    assert (len(framed), hashlib.sha256(framed).hexdigest()) == (int(extent), expected)
print(f"{len(digests)} framed edit identity vectors agree with {hashlib.sha256.__module__}")
