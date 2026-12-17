from pathlib import Path
import hashlib, os, runpy, socket, stat, sys
here=Path(__file__).resolve().parent
generated=here/"🗑️generated"
CUT="c12174b71443db423bf7cdb070ee0ae3bc9b7e839cb022840e79a4dbe0db20a0"
attempt="hub-held-c121-dec17"
trace=generated/"hub-unit-stage-held-c121-dec17.txt"

def ensure_ports(ports):
 for port in ports:
  with socket.socket() as sock: sock.bind(("127.0.0.1",port))

def main():
 ensure=runpy.run_path(str(here/"hub-expanded-retry.py"))["ensure_previous"]
 ensure(((generated/"hub-repaired-local-trace-dec16-owner",130),(generated/"hub-expanded-trace-dec16-owner",75),(generated/"hub-expanded-retry-dec16-owner",1),(generated/"hub-held-cut-dec17-owner",1),(generated/"hub-held-cut-retry-dec17-owner",75),(generated/"hub-held-cut-second-dec17-owner",1),(generated/"hub-held-cut-third-dec17-owner",1),(generated/"hub-held-cut-fourth-dec17-owner",1),(generated/"hub-held-cut-diagnostic-dec17-owner",1),(generated/"hub-held-cut-fifth-dec17-owner",1),(generated/"hub-held-cut-sixth-dec17-owner",1),(generated/"hub-held-cut-seventh-dec17-owner",1)),extra_pids=(6076,6077,6102,8233,43599,61063,69727,72967,86641,87800,89732,91391,94476,98330,6816))
 ensure_ports((8791,6084))
 if not stat.S_ISREG(trace.lstat().st_mode): raise ValueError("regular trace file required")
 os.kill(29220,0)
 rows=Path("/Users/ueli/.lv/o/3f08/c/c12174b71443/.snapshot.rows")
 if hashlib.sha256(rows.read_bytes()).hexdigest()!=CUT: raise RuntimeError("held source digest mismatch")
 scheduler_cut="ddb5623e9f508a32c34cd84bfc80f428a3c12a0b61b7405257850a1f977c675c"
 os.kill(63057,0)
 scheduler_rows=Path("/Users/ueli/.lv/o/3f08/c/ddb5623e9f50/.snapshot.rows")
 if hashlib.sha256(scheduler_rows.read_bytes()).hexdigest()!=scheduler_cut: raise RuntimeError("held scheduler digest mismatch")
 os.environ["S_HUB_SCHEDULER_CUT"]=scheduler_cut
 os.environ["SEMIO_UNIT_CACHE_STAGE_TRACE"]=str(trace)
 os.environ["SEMIO_DIAGNOSTICS"]="timing"
 os.environ["SEMIO_REPO_PROFILE"]="json"
 os.environ["SEMIO_UNIT_CACHE_REMOTE"]="off"
 os.environ["S_HUB_EXACT_SOURCE_CUT"]=CUT
 sys.argv=[str(here/"hub-user-route-supervisor.py"),attempt]
 runpy.run_path(sys.argv[0],run_name="__main__")

if __name__=="__main__": main()
