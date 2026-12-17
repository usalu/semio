from pathlib import Path
import os, runpy, socket, stat, sys
here = Path(__file__).resolve().parent
generated = here / "🗑️generated"
trace = generated / "hub-unit-stage-expanded-retry-dec16.txt"

def ensure_previous(owners, port=8789, extra_pids=()):
 for directory, expected in owners:
  if int((directory / "owner.exit").read_text()) != expected: raise RuntimeError("previous owner exit mismatch")
  pid = int((directory / "owner.pid").read_text())
  try: os.kill(pid, 0)
  except ProcessLookupError: pass
  else: raise RuntimeError("previous owner still exists")
 for pid in extra_pids:
  try: os.kill(pid, 0)
  except ProcessLookupError: pass
  else: raise RuntimeError("previous owner still exists")
 with socket.socket() as sock:
  sock.settimeout(1)
  if sock.connect_ex(("127.0.0.1", port)) == 0: raise RuntimeError("Hub port occupied")

def main():
 ensure_previous(((generated / "hub-repaired-local-trace-dec16-owner", 130), (generated / "hub-expanded-trace-dec16-owner", 75)), extra_pids=(6076, 6077, 6102, 8233, 43599))
 if not stat.S_ISREG(trace.lstat().st_mode): raise ValueError("regular trace file required")
 os.environ["SEMIO_UNIT_CACHE_STAGE_TRACE"] = str(trace)
 os.environ["SEMIO_UNIT_CACHE_REMOTE"] = "off"
 os.environ.pop("S_HUB_EXACT_SOURCE_CUT", None)
 sys.argv = [str(here / "hub-user-route-supervisor.py"), "hub-expanded-retry-dec16"]
 runpy.run_path(sys.argv[0], run_name="__main__")

if __name__ == "__main__": main()
