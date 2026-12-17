"""🧹 Independently verify the neutral reap ownership law with SQLite transactions."""
from concurrent.futures import ThreadPoolExecutor
from contextlib import closing
import json
from pathlib import Path
import sqlite3
import tempfile
from threading import Barrier

fixture = Path("🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record/🧪️tests/reap-concurrency.json")
contract = json.loads(fixture.read_text())
expected = contract["expected"]
ticket = Path(__file__).resolve().parent

with tempfile.TemporaryDirectory(prefix="reap-oracle-", dir=ticket / "🗑️generated") as work:
    database = Path(work) / "ledger.sqlite"
    with closing(sqlite3.connect(database, isolation_level=None)) as owner:
        owner.execute("create table runs(pid integer primary key, state text not null, reason text)")
        owner.executemany("insert into runs values (?, 'running', null)",
                          [(pid,) for pid in range(1, contract["runningRecords"] + 1)])
        owner.execute("insert into runs values (0, 'cancelled', null)")
        owner.execute("begin immediate")
        barrier = Barrier(contract["followers"])

        def contender():
            with closing(sqlite3.connect(database, timeout=0, isolation_level=None)) as other:
                barrier.wait(timeout=5)
                try:
                    other.execute("begin immediate")
                except sqlite3.OperationalError as error:
                    if error.sqlite_errorcode != sqlite3.SQLITE_BUSY:
                        raise
                    return 0
                reads = other.execute("select count(*) from runs where state='running'").fetchone()[0]
                other.execute("rollback")
                return reads

        with ThreadPoolExecutor(contract["followers"]) as pool:
            follower_reads = sum(pool.map(lambda _: contender(), range(contract["followers"])))
        assert follower_reads == expected["followerProcessReads"]
        owner_reads = owner.execute("select count(*) from runs where state='running'").fetchone()[0]
        assert owner_reads == expected["ownerReads"]
        outcome = owner.execute("update runs set state='abandoned', reason='owner-gone' where pid=1 and state='running'")
        assert outcome.rowcount == expected["reaped"]
        owner.execute("commit")
        assert owner.execute("select reason from runs where pid=1").fetchone()[0] == expected["reason"]
        assert owner.execute("select state from runs where pid=2").fetchone()[0] == expected["unknownState"]
        assert owner.execute("select state from runs where pid=0").fetchone()[0] == expected["cancelledState"]

        with closing(sqlite3.connect(database, timeout=0, isolation_level=None)) as interrupted:
            interrupted.execute("begin immediate")
            interrupted.execute("update runs set state='abandoned' where pid=2")
        owner.execute("begin immediate")
        assert owner.execute("select state from runs where pid=2").fetchone()[0] == "running"
        owner.execute("rollback")
        print(json.dumps({"followerReads": follower_reads, "ownerReads": owner_reads, "abandoned": outcome.rowcount}))
