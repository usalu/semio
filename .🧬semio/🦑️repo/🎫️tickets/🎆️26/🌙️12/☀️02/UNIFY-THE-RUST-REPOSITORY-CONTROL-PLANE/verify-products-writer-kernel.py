"""🔐 Observe actual parent-owned SQLite exclusion through independent POSIX lock evidence."""
import ctypes
import fcntl
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile

SHARED_FIRST = 0x40000002
SHARED_SIZE = 510

fields = dict(start=("start", ctypes.c_int64), length=("length", ctypes.c_int64),
              pid=("pid", ctypes.c_int32), kind=("kind", ctypes.c_int16),
              origin=("origin", ctypes.c_int16))

class Flock(ctypes.Structure):
    """🧱 The declared 64-bit platform record-lock ABI."""
    _fields_ = [fields[name] for name in (
        ("start", "length", "pid", "kind", "origin") if sys.platform=="darwin"
        else ("kind", "origin", "start", "length", "pid")
    )]

def observe(path):
    """🔎 Inspect the read-conflicting lock without taking a lock or changing SQLite state."""
    ask = Flock(start=SHARED_FIRST,length=SHARED_SIZE,kind=fcntl.F_RDLCK,origin=os.SEEK_SET)
    with path.open("rb") as file:
        result = Flock.from_buffer_copy(fcntl.fcntl(file,fcntl.F_GETLK,bytes(ask)))
    return {key:getattr(result,key) for key,_ in result._fields_}|{"parent":os.getppid()}

if len(sys.argv)>1:
    print(json.dumps(observe(Path(sys.argv[1]))))
    raise SystemExit(0)

def child(path):
    """🔗 Ask a real cooperating child to independently inspect its parent's lock."""
    return json.loads(subprocess.check_output([sys.executable,__file__,str(path)], timeout=5))

with tempfile.TemporaryDirectory(prefix="products-kernel-",dir=Path(__file__).parent/"🗑️generated") as path:
    guard=Path(path)/"writer.sqlite"
    with sqlite3.connect(guard,isolation_level=None) as conn:
        assert conn.execute("PRAGMA journal_mode=delete").fetchone()==("delete",)
        conn.execute("CREATE TABLE state (x)")
        idle=child(guard)
        assert idle["kind"]==fcntl.F_UNLCK, idle
        conn.execute("BEGIN")
        conn.execute("SELECT * FROM state").fetchall()
        shared=child(guard)
        assert shared["kind"]==fcntl.F_UNLCK, shared
        conn.execute("ROLLBACK;")
        conn.execute("BEGIN IMMEDIATE")
        reserved=child(guard)
        assert reserved["kind"]==fcntl.F_UNLCK, reserved
        conn.execute("ROLLBACK;")
        conn.execute("BEGIN EXCLUSIVE")
        exclusive=child(guard)
        assert exclusive["kind"]==fcntl.F_WRLCK and exclusive["pid"]==exclusive["parent"]==os.getpid(), exclusive
        assert exclusive["start"]<=SHARED_FIRST and exclusive["start"]+exclusive["length"]>=SHARED_FIRST+SHARED_SIZE,exclusive
        conn.execute("ROLLBACK;")
        released=child(guard)
        assert released["kind"]==fcntl.F_UNLCK, released
        print(json.dumps({"idle":idle,"shared":shared,"reserved":reserved,"exclusive":exclusive,"released":released}))
