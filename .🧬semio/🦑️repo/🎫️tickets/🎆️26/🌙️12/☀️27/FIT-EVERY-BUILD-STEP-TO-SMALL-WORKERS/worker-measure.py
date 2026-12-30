#!/usr/bin/env python3
"""📏 Measures on THIS machine, changes nothing in the checkout, ends by itself after at most ten minutes.
Misst auf DIESEM Rechner, ändert nichts im Checkout, endet spätestens nach zehn Minuten von selbst.
1. Does macOS lose file changes here? / Verliert macOS hier Dateiänderungen? (scratch folder of its own, removed at the end)
2. How long do everyday commands take with the change journal on and off, and `git status` with and without git's file monitor?
Result / Ergebnis: file-events/result-<machine>.json beside this script. usage: python3 -I worker-measure.py"""
import ctypes, ctypes.util, json, os, shutil, signal, socket, subprocess, sys, threading, time, uuid
HERE = os.path.dirname(os.path.abspath(__file__)); ROOT = os.path.expanduser("~/Documents/semio"); BEGAN = time.time(); LIMIT = 570
left = lambda: LIMIT - (time.time() - BEGAN)
result = {"machine": socket.gethostname(), "began": time.strftime("%Y-%m-%d %H:%M:%S"), "load": os.getloadavg()[0]}
print(__doc__.split("usage")[0]); print("Starting, up to ten minutes. / Start, bis zu zehn Minuten.", flush=True)

def losses(count=60):
    cs = ctypes.CDLL("/System/Library/Frameworks/CoreServices.framework/CoreServices"); cf = ctypes.CDLL("/System/Library/Frameworks/CoreFoundation.framework/CoreFoundation"); sysl = ctypes.CDLL("/usr/lib/libSystem.dylib")
    p = ctypes.c_void_p; root = os.path.realpath(os.path.expanduser("~/.local/share/semio")); os.makedirs(root, exist_ok=True); root += "/measure-" + uuid.uuid4().hex[:8]; os.makedirs(root); got = {}; marks = [0]
    CB = ctypes.CFUNCTYPE(None, p, p, ctypes.c_size_t, ctypes.POINTER(ctypes.c_char_p), ctypes.POINTER(ctypes.c_uint32), ctypes.POINTER(ctypes.c_uint64))
    def heard(_s, _i, n, paths, flags, _ids):
        for k in range(n):
            if flags[k] & 7: marks[0] += 1
            got.setdefault(os.fsdecode(paths[k]).rsplit("/", 1)[-1], time.time())
    keep = CB(heard); cf.CFStringCreateWithCString.restype = cf.CFArrayCreate.restype = cs.FSEventStreamCreate.restype = sysl.dispatch_queue_create.restype = p
    cf.CFStringCreateWithCString.argtypes = [p, ctypes.c_char_p, ctypes.c_uint32]; text = p(cf.CFStringCreateWithCString(None, root.encode(), 0x08000100)); cf.CFArrayCreate.argtypes = [p, ctypes.POINTER(p), ctypes.c_long, p]; paths = cf.CFArrayCreate(None, ctypes.byref(text), 1, ctypes.addressof(ctypes.c_void_p.in_dll(cf, "kCFTypeArrayCallBacks")))
    cs.FSEventStreamCreate.argtypes = [p, CB, p, p, ctypes.c_uint64, ctypes.c_double, ctypes.c_uint32]; stream = cs.FSEventStreamCreate(None, keep, None, paths, 2**64 - 1, 0.005, 0x12)
    sysl.dispatch_queue_create.argtypes = [ctypes.c_char_p, p]; queue = sysl.dispatch_queue_create(b"measure", None); cs.FSEventStreamSetDispatchQueue.argtypes = [p, p]
    for name in ("Start", "Stop", "Invalidate", "Release"): getattr(cs, "FSEventStream" + name).argtypes = [p]
    try:
        cs.FSEventStreamSetDispatchQueue(stream, queue); cs.FSEventStreamStart(stream); time.sleep(2); wrote = {}
        for k in range(count): wrote[f"f{k}"] = time.time(); open(f"{root}/f{k}", "w").close(); time.sleep(0.3)
        time.sleep(20); late = sorted(got[k] - w for k, w in wrote.items() if k in got)
        return {"files": count, "never reported": len([k for k in wrote if k not in got]), "loss marks": marks[0], "median s": round(late[len(late) // 2], 2) if late else None, "latest s": round(late[-1], 2) if late else None}
    finally: cs.FSEventStreamStop(stream); cs.FSEventStreamInvalidate(stream); cs.FSEventStreamRelease(stream); shutil.rmtree(root, ignore_errors=True)

def timed(command, **extra):
    if left() < 15: return "no time left"
    began = time.time(); run = subprocess.Popen(command, cwd=ROOT, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, env={**os.environ, "GIT_OPTIONAL_LOCKS": "0", **extra}, start_new_session=True)
    try: return [round(time.time() - began, 1) if (code := run.wait(timeout=min(60, left()))) is not None else None, code]
    except subprocess.TimeoutExpired: os.killpg(run.pid, signal.SIGTERM); run.wait(); return "over 60 s, ended"

try:
    if sys.platform != "darwin": sys.exit("only for macOS / nur für macOS")
    result["losses 1"] = losses(); print("losses:", result["losses 1"], flush=True)
    result["fseventsd"] = [l.split()[:3] for l in subprocess.run(["ps", "-axo", "rss=,time=,etime=,comm="], capture_output=True, text=True).stdout.splitlines() if l.rstrip().endswith("/fseventsd")]
    off = {"GIT_CONFIG_COUNT": "1", "GIT_CONFIG_KEY_0": "core.fsmonitor", "GIT_CONFIG_VALUE_0": "false"}; test = "🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📜️changes/🗻️mount/🧪️tests/🟦️.ts"
    rows = {"git status, monitor as set": (["git", "status", "--porcelain", "-uno"], {}), "git status, no monitor": (["git", "status", "--porcelain", "-uno"], off)}
    for value in ("on", "off"):
        for name, command in (("show projects", ["repo", "show", "projects", "--language=en"]), ("test-file", ["repo", "test-file", test, "--language=en"])): rows[f"{name}, journal {value}"] = (command, {"SEMIO_REPO_CHANGES": value})
    times = result["seconds and exit code"] = {name: [] for name in rows}
    for turn in range(5):
        for name, (command, extra) in rows.items(): times[name].append(timed(command, **extra)); print(name, times[name][-1], flush=True)
    if left() > 45: result["losses 2"] = losses()
finally:
    result["took s"] = round(time.time() - BEGAN); os.makedirs(HERE + "/file-events", exist_ok=True); target = f"{HERE}/file-events/result-{socket.gethostname().split('.')[0]}.json"; open(target, "w").write(json.dumps(result, ensure_ascii=False, indent=1) + "\n"); print("Done, thank you. / Fertig, danke:", target)
