from pathlib import Path
import os, runpy, socket, stat, sys
here = Path(__file__).resolve().parent
generated = here / "🗑️generated"
trace = generated / "hub-unit-stage-expanded-dec16.txt"
if not stat.S_ISREG(trace.lstat().st_mode): raise ValueError("regular trace file required")
def ensure_available(pid: int, port: int = 8789) -> None:
 try: os.kill(pid, 0)
 except ProcessLookupError: pass
 else: raise RuntimeError("previous owner still exists")
 with socket.socket() as sock:
  sock.settimeout(1)
  if sock.connect_ex(("127.0.0.1", port)) == 0: raise RuntimeError("Hub port occupied")

def main() -> None:
 marker = generated / "hub-repaired-local-trace-dec16-owner/owner.pid"
 ensure_available(int(marker.read_text()))
 os.environ["SEMIO_UNIT_CACHE_STAGE_TRACE"] = str(trace)
 os.environ["SEMIO_UNIT_CACHE_REMOTE"] = "off"
 os.environ.pop("S_HUB_EXACT_SOURCE_CUT", None)
 sys.argv = [str(here / "hub-user-route-supervisor.py"), "hub-expanded-trace-dec16"]
 runpy.run_path(sys.argv[0], run_name="__main__")

if __name__ == "__main__": main()
