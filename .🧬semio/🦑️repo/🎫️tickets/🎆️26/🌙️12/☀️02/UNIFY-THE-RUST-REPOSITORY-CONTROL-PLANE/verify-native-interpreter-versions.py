'''🐍 Qualify Python's actual provisioned series selection and public version custody.'''
import json
from pathlib import Path
import runpy
import shlex
import signal
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True
ticket = Path(__file__).resolve().parent
proof = runpy.run_path(str(ticket/"verify-native-version-family.py"))
fixture, generated, root, state_alias, host, toolchains = (
    proof[key] for key in ("fixture","generated","root","state_alias","host","toolchains")
)
marker, probe = proof["marker"], proof["probe"]
runtimes = toolchains["python"]["interpreters"]
main_series, oracle_series = (runtimes[name]["series"] for name in ("main","oracle"))
layout = toolchains["python"]["layout"]["interpreters"]


def install(name, tool, version, *, marker_present=True, executable_present=True, slow=False):
    home = state_alias/"b/t/m"/layout/name
    program = home/"bin/python3"
    program.parent.mkdir(parents=True,exist_ok=True)
    marker_file = home/".toolchain.json"
    if marker_present:
        marker_file.write_text("fixture installation marker")
    elif marker_file.exists():
        marker_file.unlink()
    if executable_present:
        body = f'''#!/bin/sh
[ "$*" = --version ] || exit 78
printf '%s|%s|%s\\n' {shlex.quote(tool)} "$SEMIO_HOST_CAPACITY_GRANT" "$SEMIO_HOST_CAPACITY_PLAN" >> "$SEMIO_VERSION_PROBE_CALLS"
'''
        if slow:
            body += '''printf '%s\\n' "$$" > "$SEMIO_VERSION_PROBE_PID"
while :; do /bin/sleep 1; done
'''
        else:
            body += f"printf '%s\\n' {shlex.quote('Python '+version+' fixture Größe')} >&2\n"
        program.write_text(body)
        program.chmod(0o755)
    elif program.exists():
        program.unlink()
    return program


def check_clean(gate, env):
    fixture.check_clean(gate, env)


def controls():
    output = []
    with tempfile.TemporaryDirectory(prefix="vp-", dir=generated) as scratch:
        scratch = Path(scratch)
        scoped = scratch/"state"
        scoped.mkdir()
        state_alias.symlink_to(scoped, target_is_directory=True)
        try:
            dependency = scoped/"b/d/m"
            dependency.mkdir(parents=True)
            (dependency/"j").symlink_to((root/"node_modules").resolve().parent.parent, target_is_directory=True)
            proof["install"](proof["rows"]["uv"])
            preferred_name = f"cpython-{main_series}.9-\uE000"
            chosen = install(preferred_name,"python",f"{main_series}.9")
            smaller = [f"cpython-{main_series}.9-😀", f"cpython-{main_series}.10"]
            for name in smaller:
                install(name,"wrong-interpreter",f"{main_series}.1")
            fresh = f"cpython-{main_series}.99"
            install(fresh,"wrong-interpreter",f"{main_series}.1", marker_present=False)
            install(f"cpython-{main_series}.98","wrong-interpreter",f"{main_series}.1", executable_present=False)
            oracle = f"cpython-{oracle_series}.13"
            oracle_path = install(oracle,"python-oracle",f"{oracle_series}.13")
            order = ("python", "uv", "python-oracle", "python")
            gate, env, calls, _ = proof["prepare"](scratch/"mixed-native","de")
            env["SEMIO_TOOL_PYTHON"] = env["SEMIO_TOOL_GO"]
            actual = proof["run"]("de",env,*order)
            assert actual.returncode == 0 and marker in actual.stderr and b"door.runtime" not in actual.stderr, (actual.stdout,actual.stderr[-7000:])
            lines = actual.stdout.decode().splitlines()
            assert [line.split()[0] for line in lines[1:-2]] == list(order) and lines[-1] == "Laufzeit: natives Repo", lines
            assert str(chosen) in lines[1] and str(oracle_path) in lines[3], lines
            grants = proof["details"](calls)
            assert [tool for tool,_,_ in grants] == list(order)
            assert len({grant for _,grant,_ in grants}) == len(order)
            for tool, grant, plan in grants:
                assert grant == plan["id"] and plan["jobs"]==1
                assert (plan["fixedMegabytes"] == 512 if tool=="uv" else 1024 <= plan["fixedMegabytes"] <= 2048), (tool,plan)
            check_clean(gate,env)
            output.append({"case":"lexical-series-order-with-installation-marker","locations":[str(chosen),str(oracle_path)],"fixedMB":[plan["fixedMegabytes"] for _,_,plan in grants]})

            install(preferred_name,"python","3.13.5")
            gate, env, calls, _ = proof["prepare"](scratch/"mismatch","en")
            actual = proof["run"]("en",env,"python","uv")
            assert actual.returncode == 1 and marker in actual.stderr and b"door.runtime" not in actual.stderr, (actual.stdout,actual.stderr[-7000:])
            assert b"3.13.5" in actual.stdout and b"differs" in actual.stdout and actual.stdout.endswith(b"Runtime: native Repo\n")
            assert [tool for tool,_,_ in proof["details"](calls)] == ["python","uv"]
            check_clean(gate,env)
            output.append({"case":"mismatch-with-later-archive","exit":actual.returncode})

            install(oracle,"python-oracle",f"{oracle_series}.13",marker_present=False)
            gate, env, calls, _ = proof["prepare"](scratch/"missing","en")
            actual = proof["run"]("en",env,"python-oracle")
            assert actual.returncode == 1 and marker in actual.stderr and probe not in actual.stderr and b"missing" in actual.stdout and not calls.exists(), (actual.stdout,actual.stderr[-7000:])
            check_clean(gate,env)
            output.append({"case":"interpreter-without-marker","exit":actual.returncode})

            gate, env, calls, _ = proof["prepare"](scratch/"unsupported","en")
            actual = proof["run"]("en",env,"python","bazel","uv")
            assert marker not in actual.stderr and b"door.runtime" in actual.stderr and not calls.exists(), (actual.stdout,actual.stderr[-7000:])
            check_clean(gate,env)
            output.append({"case":"unsupported-mixed-selection-falls-through-before-any-probe","exit":actual.returncode})

            install(oracle,"python-oracle",f"{oracle_series}.13",slow=True)
            gate, env, calls, pid_file = proof["prepare"](scratch/"cancel","en")
            child = subprocess.Popen(proof["command"]("en","uv","python-oracle","python"),cwd=root,env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
            try:
                until = time.monotonic()+35
                while (not pid_file.exists() or not pid_file.stat().st_size) and child.poll() is None and time.monotonic()<until:
                    time.sleep(.025)
                assert pid_file.exists() and pid_file.stat().st_size
                child_pid = int(pid_file.read_text())
                grant, = (json.loads(path.read_bytes()) for path in (gate/"grants").glob("*.json"))
                assert grant["operation"]=="command" and grant["pid"]==child.pid and 1024 <= grant["reservedMegabytes"] <= 2048, grant
                child.send_signal(signal.SIGINT)
                stdout, stderr = child.communicate(timeout=10)
                assert child.returncode==130 and not stdout and marker in stderr, (stdout,stderr[-7000:])
                assert [tool for tool,_,_ in proof["details"](calls)] == ["uv","python-oracle"]
                try:
                    import os
                    os.kill(child_pid,0)
                except ProcessLookupError:
                    pass
                else:
                    raise AssertionError(f"Unreaped Python: {child_pid}")
                check_clean(gate,env)
                output.append({"case":"reap-interpreter-and-skip-subsequent-tool","exit":130})
            finally:
                if child.poll() is None:
                    child.kill()
                    child.communicate(timeout=5)
        finally:
            state_alias.unlink()
    print(json.dumps(output,indent=2))


def installed():
    reports = []
    with tempfile.TemporaryDirectory(prefix="vr-",dir=generated) as scratch:
        for locale in ("en","de"):
            outputs = {}
            for actor, marked in ((fixture.predecessor,False),(fixture.candidate,True)):
                gate, env = fixture.prepare(Path(scratch)/f"{locale}-{marked}",locale,marked)
                env.pop("SEMIO_RUNTIME",None)
                invocation = [actor,"--repo",root,"--lang="+locale,"tools","verify","python","uv","python-oracle"]
                start = time.monotonic()
                child = subprocess.Popen(invocation,cwd=root,env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
                try:
                    output, err = child.communicate(timeout=100)
                except subprocess.TimeoutExpired:
                    child.send_signal(signal.SIGINT)
                    output, err = child.communicate(timeout=10)
                    raise AssertionError((locale,marked,output,err[-8000:]))
                assert child.returncode==0 and (marker in err,b"door.runtime" in err)==(marked,not marked), (locale,marked,output,err[-8000:])
                if marked:
                    assert err.count(probe)==3
                    check_clean(gate,env)
                outputs[marked]=output.splitlines()
                reports.append({"locale":locale,"native":marked,"milliseconds":round((time.monotonic()-start)*1000,1)})
            assert outputs[False][:-1]==outputs[True][:-1] and b"Bun " in outputs[False][-1] and b"Repo" in outputs[True][-1], outputs
    print(json.dumps(reports,indent=2))


if __name__=="__main__":
    installed() if "--installed" in sys.argv[4:] else controls()
