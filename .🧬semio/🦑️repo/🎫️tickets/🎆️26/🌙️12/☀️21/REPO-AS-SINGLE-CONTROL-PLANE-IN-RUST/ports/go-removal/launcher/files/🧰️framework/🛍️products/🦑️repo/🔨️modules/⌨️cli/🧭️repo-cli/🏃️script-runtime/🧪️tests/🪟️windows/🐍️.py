"""🐍️ Independent oracle of the Win32 job limit layout (ctypes with 64-bit fields) and the process creation flag."""
import ctypes
import json
import pathlib
import subprocess
import sys

FIXTURES = pathlib.Path(__file__).resolve().parents[5] / "🚀️launcher/🧪️tests/🧫️fixtures"
JOB = json.loads((FIXTURES / "🪟️windows-contract/🔣️.json").read_text(encoding="utf-8"))["jobLayout"]
CHILDREN = json.loads((FIXTURES / "🫥️hidden-children/🔣️.json").read_text(encoding="utf-8"))
LARGE, DWORD, SIZE = ctypes.c_int64, ctypes.c_uint32, ctypes.c_uint64


class Basic(ctypes.Structure):
    """📐️ JOBOBJECT_BASIC_LIMIT_INFORMATION on a 64-bit host."""

    _fields_ = [("process_time", LARGE), ("job_time", LARGE), ("flags", DWORD), ("minimum", SIZE), ("maximum", SIZE),
                ("processes", DWORD), ("affinity", SIZE), ("priority", DWORD), ("scheduling", DWORD)]


class Extended(ctypes.Structure):
    """📐️ JOBOBJECT_EXTENDED_LIMIT_INFORMATION on a 64-bit host."""

    _fields_ = [("basic", Basic), ("counters", SIZE * 6), ("process_memory", SIZE), ("job_memory", SIZE),
                ("peak_process", SIZE), ("peak_job", SIZE)]


observed = {"size": ctypes.sizeof(Extended), "limitFlagsOffset": Extended.basic.offset + Basic.flags.offset,
            "ioCountersOffset": Extended.counters.offset, "processMemoryLimitOffset": Extended.process_memory.offset}
failed = [] if observed == JOB else ["jobLayout"]
flag = getattr(subprocess, "CREATE_NO_WINDOW", 0x08000000)
if (flag, int(CHILDREN["createNoWindowHex"], 16)) != (CHILDREN["createNoWindow"], CHILDREN["createNoWindow"]):
    failed.append("createNoWindow")
print(json.dumps(failed))
sys.exit(1 if failed else 0)
