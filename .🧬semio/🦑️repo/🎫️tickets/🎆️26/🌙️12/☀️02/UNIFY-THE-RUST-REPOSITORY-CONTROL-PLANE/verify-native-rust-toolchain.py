'''🦀 Qualify Rustup and the active Rust toolchain as native read-only version probes.'''
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import runpy
import shlex
import signal
import subprocess
import sys
import tempfile
import time
import threading
import tomllib

sys.dont_write_bytecode = True
ticket = Path(__file__).resolve().parent
runtime = runpy.run_path(str(ticket/"verify-native-runtime-versions.py"))
proof, fixture, generated, root, state_alias = (
    runtime[key] for key in ("proof","fixture","generated","root","state_alias")
)
marker, probe = runtime["marker"], runtime["probe"]
node_pin = runtime["node_pin"]
assets = json.loads((root/runtime["bootstrap"]).read_bytes())["definitions"]["Pins"]["const"]["assets"]
rustup_pin = next(row["version"] for row in assets if row["tool"]=="rustup")
rust_pin = tomllib.loads((root/"rust-toolchain.toml").read_text())["toolchain"]["channel"]


def install(path, *, slow=False):
    path.parent.mkdir(parents=True,exist_ok=True)
    source = f'''#!/bin/sh
[ "$RUSTUP_AUTO_INSTALL" = 0 ] || exit 85
case "$*" in
  --version) row=rustup; result={shlex.quote("rustup "+rustup_pin)} ;;
  "show active-toolchain") row=rust; result={shlex.quote(rust_pin+"-fixture (overridden by root)")} ;;
  *) exit 78 ;;
esac
printf '%s|%s|%s\\n' "$row" "$SEMIO_HOST_CAPACITY_GRANT" "$SEMIO_HOST_CAPACITY_PLAN" >> "$SEMIO_VERSION_PROBE_CALLS"
'''
    if slow:
        source += '''if [ "$row" = rust ]; then
  printf '%s\\n' "$$" > "$SEMIO_VERSION_PROBE_PID"
  while :; do /bin/sleep 1; done
fi
'''
    source += '''printf '%s\\n' "$result" >&2
'''
    path.write_text(source)
    path.chmod(0o755)
    return path


def prepare(scope, locale):
    gate, env, calls, pid = runtime["prepare"](scope, locale)
    decoy = Path(env["SEMIO_TOOL_GO"])
    env.update(RUSTUP_AUTO_INSTALL="1",SEMIO_TOOL_RUSTUP=str(decoy))
    return gate, env, calls, pid


def controls():
    output = []
    with tempfile.TemporaryDirectory(prefix="ru-",dir=generated) as scratch:
        scratch = Path(scratch)
        scoped = scratch/"state"
        scoped.mkdir()
        state_alias.symlink_to(scoped,target_is_directory=True)
        try:
            dependency = scoped/"b/d/m"
            dependency.mkdir(parents=True)
            (dependency/"j").symlink_to((root/"node_modules").resolve().parent.parent,target_is_directory=True)
            proof["install"](proof["rows"]["uv"])
            gate, env, calls, _ = prepare(scratch/"mixed","de")
            preferred = install(Path(env["HOME"])/".cargo/bin/rustup")
            runtime["version_child"](Path(env["SEMIO_TOOL_RUSTUP"]).with_name("rustup"),"wrong-PATH-rustup","rustup 0.1.0")
            runtime["version_child"](Path(env["HOME"])/".local/node/bin/node","node","v"+node_pin)
            order = ("rustup","rust","uv","node")
            observed = proof["run"]("de",env,*order)
            assert observed.returncode==0 and marker in observed.stderr and b"door.runtime" not in observed.stderr, (observed.stdout,observed.stderr[-7500:])
            lines = observed.stdout.decode().splitlines()
            assert [line.split()[0] for line in lines[1:-2]]==list(order) and lines[-1]=="Laufzeit: natives Repo", lines
            assert str(preferred) in lines[1] and str(preferred) in lines[2], lines
            grants = proof["details"](calls)
            assert [tool for tool,_,_ in grants]==list(order) and len({grant for _,grant,_ in grants})==len(order), grants
            assert all(plan["jobs"]==1 for _,_,plan in grants)
            assert [plan["fixedMegabytes"] for _,_,plan in grants[:3]]==[512,512,512], grants
            fixture.check_clean(gate,env)
            output.append({"case":"rustup-home-precedes-path-and-disables-auto-install","fixedMB":[plan["fixedMegabytes"] for _,_,plan in grants]})

            gate, env, calls, _ = prepare(scratch/"path","en")
            path = install(Path(env["SEMIO_TOOL_RUSTUP"]).with_name("rustup"))
            observed = proof["run"]("en",env,"rustup","rust")
            assert observed.returncode==0 and observed.stdout.count(str(path).encode())==2 and b"door.runtime" not in observed.stderr, (observed.stdout,observed.stderr[-7500:])
            fixture.check_clean(gate,env)
            output.append({"case":"path-rustup-with-no-launcher-runtime","exit":0})

            gate, env, calls, _ = prepare(scratch/"inherited","en")
            install(Path(env["HOME"])/".cargo/bin/rustup")
            outer = [fixture.candidate,"--repo",root,"--lang=en","capacity","run","--memory=640","--",*proof["command"]("en","rustup","rust")]
            observed = subprocess.run(outer,cwd=root,env=env,capture_output=True,timeout=45)
            assert observed.returncode==0 and marker in observed.stderr and b"door.runtime" not in observed.stderr,(observed.stdout,observed.stderr[-7500:])
            facts = proof["details"](calls)
            assert [tool for tool,_,_ in facts]==["rustup","rust"] and facts[0][1]==facts[1][1], facts
            assert not list((gate/"queue").glob("*.json")) and not list((gate/"grants").glob("*.json"))
            output.append({"case":"rustup-and-rust-borrow-one-parent-booking","exit":0})

            gate, env, calls, pid_path = prepare(scratch/"cancel","en")
            install(Path(env["HOME"])/".cargo/bin/rustup",slow=True)
            child = subprocess.Popen(proof["command"]("en","rustup","rust","uv"),cwd=root,env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
            try:
                until = time.monotonic()+35
                while (not pid_path.exists() or not pid_path.stat().st_size) and child.poll() is None and time.monotonic()<until:
                    time.sleep(.025)
                assert pid_path.exists() and pid_path.stat().st_size
                child_pid = int(pid_path.read_text())
                grant, = (json.loads(path.read_bytes()) for path in (gate/"grants").glob("*.json"))
                assert grant["operation"]=="tool-query" and grant["reservedMegabytes"]==512 and grant["pid"]==child.pid, grant
                child.send_signal(signal.SIGINT)
                stdout, stderr = child.communicate(timeout=10)
                assert child.returncode==130 and not stdout and marker in stderr and b"door.runtime" not in stderr,(stdout,stderr[-7500:])
                assert [tool for tool,_,_ in proof["details"](calls)]==["rustup","rust"]
                try:
                    os.kill(child_pid,0)
                except ProcessLookupError:
                    pass
                else:
                    raise AssertionError(f"Unreaped Rustup: {child_pid}")
                fixture.check_clean(gate,env)
                output.append({"case":"cancel-during-active-toolchain-probe","exit":130})
            finally:
                if child.poll() is None:
                    child.kill()
                    child.communicate(timeout=5)
        finally:
            state_alias.unlink()
    print(json.dumps(output,indent=2))


def absent_toolchain():
    output = []
    with tempfile.TemporaryDirectory(prefix="ra-",dir=generated) as scratch:
        location = Path(scratch)/"actual"
        gate, env = fixture.prepare(location,"en",True)
        requests = []
        class ObserveRequest(BaseHTTPRequestHandler):
            def do_GET(self):
                requests.append(self.path)
                self.send_error(404)
            def log_message(self,*_unused):
                pass
        with ThreadingHTTPServer(("127.0.0.1",0),ObserveRequest) as server:
            observer = threading.Thread(target=server.serve_forever,daemon=True)
            observer.start()
            empty = location/"rustup"
            origin = f"http://127.0.0.1:{server.server_port}"
            env.update(RUSTUP_HOME=str(empty),RUSTUP_AUTO_INSTALL="1",RUSTUP_DIST_SERVER=origin,RUSTUP_UPDATE_ROOT=origin)
            env.pop("RUSTUP_TOOLCHAIN",None)
            try:
                observed = proof["run"]("en",env,"rust")
                assert observed.returncode==1 and marker in observed.stderr and probe in observed.stderr and b"door.runtime" not in observed.stderr, (observed.stdout,observed.stderr[-7500:])
                assert b"failed" in observed.stdout and not requests and not list((empty/"toolchains").glob("*")), (observed.stdout,requests)
                fixture.check_clean(gate,env)
                output.append({"case":"real-rustup-missing-toolchain-is-not-downloaded","exit":observed.returncode,"requests":requests})
            finally:
                server.shutdown()
                observer.join(timeout=3)
    print(json.dumps(output,indent=2))


if __name__=="__main__":
    if "--absent" in sys.argv[4:]:
        absent_toolchain()
    elif "--installed" in sys.argv[4:] or "--installed-native" in sys.argv[4:]:
        runtime["installed"]("--installed-native" in sys.argv[4:], "--shared-retained" in sys.argv[4:],
                             ("rustup","rust","uv","python","bun","node"))
    else:
        controls()
