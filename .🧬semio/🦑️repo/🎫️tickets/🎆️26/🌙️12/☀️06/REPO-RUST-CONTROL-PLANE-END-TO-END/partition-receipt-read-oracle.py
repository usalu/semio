"""Check the compiler partition receipt corpus through SQLite JSON and byte-length semantics."""
from pathlib import Path
import json
import sqlite3
import sys

vectors, schema = [json.loads(Path(arg).read_bytes()) for arg in sys.argv[1:]]
maximum = schema["definitions"]["Growth"]["const"]["maximumReceiptBytes"]
with sqlite3.connect(":memory:") as db:
    for row in vectors:
        record = json.dumps({"maximumPhysicalBytes": row.get("value")}, separators=(",", ":"))
        record = record.ljust(row.get("length",len(record)))
        observed, = db.execute("""
            WITH receipt(raw,value) AS (SELECT ?1,json_extract(?1,'$.maximumPhysicalBytes'))
            SELECT CASE WHEN ?2='missing' THEN 'missing'
                        WHEN ?2='file' AND length(cast(raw AS blob)) <= ?3
                             AND typeof(value)='integer' AND value>=33554432 AND value%1048576=0 THEN value
                   END FROM receipt
        """, (record, row["type"], maximum)).fetchone()
        assert observed == row["expected"], row["id"]
        print(row["id"], "ok")
