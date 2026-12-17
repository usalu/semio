"""🧭 Independently render the neutral native disk-contract outcomes with SQLite."""
from pathlib import Path
import json
import sqlite3
import sys

data = json.loads(Path(sys.argv[1]).read_bytes())["contractSelection"]
db = sqlite3.connect(":memory:")
for row in data:
    actual = db.execute("""
        with input as (select ? is_repo, ? has_store, ? publication, ? contract),
        gates as (
          select not is_repo and has_store reads_publication,
                 not is_repo and has_store and publication='fresh' reads_contract,
                 publication, contract from input)
        select case when not reads_publication or publication in ('absent','stale') then 'proceed'
               when reads_contract and contract='matching' then 'wait'
               else 'retained' end, reads_publication, reads_contract from gates
    """, (row["program"] == "repo", row["hasStore"], row["publication"], row["contract"])).fetchone()
    assert actual == (row["expect"], row["readsPublication"], row["readsContract"]), (row, actual)
    print(row["id"], *actual, sep="\t")
