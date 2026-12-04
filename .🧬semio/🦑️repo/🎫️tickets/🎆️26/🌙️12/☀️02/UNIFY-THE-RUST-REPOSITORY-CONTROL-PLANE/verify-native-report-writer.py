"""🔐 Probe the actual SQLite resource writer from an independent process."""

import hashlib
import json
from pathlib import Path
import select
import sqlite3
import subprocess
import sys
import tempfile

fixture_root, executable = map(Path, sys.argv[1:])
ticket = Path(__file__).resolve().parent
root = next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
schema = root / "🧰️framework/🔨️modules/🏃️process/🔒️leases/🧬️schema/📜️ticket.json"
policy = json.loads(schema.read_bytes())["definitions"]["RetirementPolicy"]["properties"]
resource = "repository-build-reports"

with tempfile.TemporaryDirectory(prefix="lw-", dir=fixture_root) as short:
    directory = Path(short)
    def path(name):
        return directory / (hashlib.sha256(name.encode()).hexdigest() + ".sqlite")
    admission = policy["admissionResource"]["const"]
    with sqlite3.connect(path(admission), timeout=0) as connection:
        connection.execute(policy["tableSql"]["const"])
        connection.execute("PRAGMA application_id=" + str(policy["applicationId"]["const"]))
        connection.execute("INSERT INTO semio_resource_lease VALUES(1,1,?)", (admission,))
    report = path(resource)
    invoke = [executable, report, resource, "--write"]
    for exit_normally in (True, False):
        with subprocess.Popen(invoke, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as writer:
            try:
                assert select.select([writer.stdout], [], [], 5)[0]
                assert writer.stdout.readline() == b"held\n"
                assert report.is_file()
                for sql in ("BEGIN", "BEGIN EXCLUSIVE"):
                    with sqlite3.connect(report, timeout=0, isolation_level=None) as foreign:
                        try:
                            foreign.execute(sql)
                            foreign.execute("SELECT resource FROM semio_resource_lease").fetchall()
                        except sqlite3.OperationalError as error:
                            assert error.sqlite_errorcode == sqlite3.SQLITE_BUSY
                        else:
                            raise AssertionError(f"Independent transaction unexpectedly allowed: {sql}")
                if exit_normally:
                    writer.stdin.close()
                    assert writer.wait(5) == 0
                else:
                    writer.terminate()
                    assert writer.wait(5) != 0
                with sqlite3.connect(report, timeout=0, isolation_level=None) as next_writer:
                    next_writer.execute("BEGIN EXCLUSIVE")
                    assert next_writer.execute("SELECT version,resource FROM semio_resource_lease").fetchall() == [(1,resource)]
                    next_writer.execute("ROLLBACK")
            finally:
                if writer.poll() is None:
                    writer.terminate()
                    writer.wait(5)
    with sqlite3.connect(report, timeout=0, isolation_level=None) as reader:
        reader.execute("BEGIN")
        assert reader.execute("SELECT resource FROM semio_resource_lease").fetchall() == [(resource,)]
        rejected = subprocess.run(invoke, capture_output=True, timeout=5)
        assert rejected.returncode != 0 and b"Busy" in rejected.stderr, rejected.stderr
        reader.execute("ROLLBACK")
    closed = subprocess.run(invoke, capture_output=True, input=b"", timeout=5)
    assert closed.returncode == 0 and closed.stdout == b"held\n", closed.stderr
    print("SQLite original reader and writer exclusion, first initialization, normal rollback, interrupted release, and subsequent reuse passed")
