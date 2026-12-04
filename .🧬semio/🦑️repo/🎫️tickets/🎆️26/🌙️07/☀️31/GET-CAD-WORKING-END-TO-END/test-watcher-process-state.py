"""🧪 Verify absence waits and positive identity checks use distinct process evidence."""
import ctypes
import importlib.util
from ctypes import wintypes
import json
from pathlib import Path
import sqlite3
import tempfile
import sys
import unittest
from types import SimpleNamespace
from unittest.mock import patch

HERE=Path(__file__).resolve().parent
sys.dont_write_bytecode=True
sys.path.insert(0,str(HERE))
import watch_priority_owners as process

class Function:
    def __init__(self,body):self.body=body
    def __call__(self,*args):return self.body(*args)

class Liveness(unittest.TestCase):
    def test_neutral_states_match_sqlite(self):
        rows=json.loads((HERE/"watcher-process-state-vectors.json").read_text())
        with sqlite3.connect(":memory:") as db:
            for row in rows:
                hold,proof=db.execute("select ? != 'absent', ? = 'live'",(row["state"],row["state"])).fetchone()
                self.assertEqual((bool(hold),bool(proof)),(row["hold"],row["proof"]))
                with patch.object(process,"process_state",return_value=row["state"]):
                    self.assertEqual(process.alive(42),row["hold"])
                    self.assertEqual(process.confirmed_alive(42),row["proof"])
    def test_posix_states(self):
        for error,expected in ((None,"live"),(ProcessLookupError(),"absent"),(PermissionError(),"unknown"),(OSError(),"unknown")):
            def kill(*_):
                if error is not None:raise error
            with self.subTest(expected=expected),patch.object(process,"os",SimpleNamespace(name="posix",kill=kill)):
                self.assertEqual(process.process_state(42),expected)
    def test_windows_probe_preserves_access_denied_and_query_failure(self):
        for handle,error,ok,code,expected in ((0,87,False,0,"absent"),(0,5,False,0,"unknown"),(1,0,False,0,"unknown"),(1,0,True,259,"live"),(1,0,True,0,"absent")):
            closed=[]
            def exit_code(_handle,out):
                ctypes.cast(out,ctypes.POINTER(wintypes.DWORD))[0]=code
                return ok
            kernel=SimpleNamespace(OpenProcess=Function(lambda *_:handle),GetExitCodeProcess=Function(exit_code),CloseHandle=Function(lambda h:closed.append(h)))
            with self.subTest(expected=expected):
                self.assertEqual(process.windows_process_state(42,kernel,lambda:error),expected)
                self.assertEqual(closed,[handle] if handle else [])

    def test_managed_wait_refuses_unknown_owner_or_warden(self):
        spec=importlib.util.spec_from_file_location("managed",HERE/"watch-cad-managed-after-warm.py")
        managed=importlib.util.module_from_spec(spec);spec.loader.exec_module(managed)
        with tempfile.TemporaryDirectory(dir=HERE/"🗑️generated") as folder:
            (Path(folder)/"state.json").write_text(json.dumps({"atMs":1000,"mode":"enforce","hold":False,"pid":42}))
            for owner_waits,warden_confirmed,expected in ((True,True,False),(False,False,False),(False,True,True)):
                clock=[0]
                def sleep(_):clock[0]+=1
                with self.subTest(owner_waits=owner_waits,warden_confirmed=warden_confirmed), \
                     patch.object(managed,"ALIVE",return_value=owner_waits), \
                     patch.object(managed,"CONFIRMED_ALIVE",return_value=warden_confirmed), \
                     patch.object(managed.time,"monotonic",side_effect=lambda:clock[0]), \
                     patch.object(managed.time,"time",return_value=1), \
                     patch.object(managed.time,"sleep",side_effect=sleep), \
                     patch.object(managed.shutil,"disk_usage",return_value=SimpleNamespace(free=100)):
                    self.assertEqual(managed.wait_ready([17],Path(folder),1,1,lambda _:None),expected)

if __name__=="__main__":unittest.main()
