'''🟢 Qualifies Bun and Node version selection without entering their script runtime.'''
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

sys.dont_write_bytecode = True
ticket = Path(__file__).resolve().parent
proof = runpy.run_path(str(ticket/"verify-native-version-family.py"))
interpreter = runpy.run_path(str(ticket/"verify-native-interpreter-versions.py"))
fixture, generated, root, state_alias, host, toolchains = (
    proof[key] for key in ("fixture","generated","root","state_alias","host","toolchains")
)
marker, probe = proof["marker"], proof["probe"]
runtime = "🧰️framework/🛍️products/🦑️repo/🔨️modules/"
setup = Path(runtime)/"📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🟦️bun/🧬️schema/🔣️.json"
bootstrap = Path(runtime)/"🔩️native/🥾️bootstrap/🧬️schema/🔣️.json"
bun_release = json.loads((root/setup).read_bytes())["definitions"]["Release"]["const"]
platform, architecture = host.split("-")
bun_archive = next(row["sha256"] for row in bun_release["distributions"] if
                   row["platform"]==platform and row["arch"]==architecture and not row["musl"])
node_pin = next(row["version"] for row in json.loads((root/bootstrap).read_bytes())["definitions"]["Pins"]["const"]["assets"] if row["tool"]=="node")


def version_child(program, label, version, *, slow=False):
    program.parent.mkdir(parents=True,exist_ok=True)
    body = f'''#!/bin/sh
[ "$*" = --version ] || exit 78
printf '%s|%s|%s\\n' {shlex.quote(label)} "$SEMIO_HOST_CAPACITY_GRANT" "$SEMIO_HOST_CAPACITY_PLAN" >> "$SEMIO_VERSION_PROBE_CALLS"
'''
    if slow:
        body += '''printf '%s\\n' "$$" > "$SEMIO_VERSION_PROBE_PID"
while :; do /bin/sleep 1; done
'''
    else:
        body += f"printf '%s\\n' {shlex.quote(version)} >&2\n"
    program.write_text(body)
    program.chmod(0o755)
    return program


def prepare(scope, locale):
    gate, env, calls, pid = proof["prepare"](scope, locale)
    decoy = Path(env["SEMIO_TOOL_GO"])
    env.update(SEMIO_TOOL_NODE=str(decoy), SEMIO_TOOL_BUN=str(decoy))
    return gate, env, calls, pid


def controls():
    output = []
    with tempfile.TemporaryDirectory(prefix="vt-", dir=generated) as scratch:
        scratch = Path(scratch)
        scoped = scratch/"state"
        scoped.mkdir()
        state_alias.symlink_to(scoped, target_is_directory=True)
        try:
            dependency = scoped/"b/d/m"
            dependency.mkdir(parents=True)
            (dependency/"j").symlink_to((root/"node_modules").resolve().parent.parent, target_is_directory=True)
            proof["install"](proof["rows"]["uv"])
            main, oracle = (toolchains["python"]["interpreters"][name]["series"] for name in ("main","oracle"))
            interpreter["install"](f"cpython-{main}.7","python",f"{main}.7")
            interpreter["install"](f"cpython-{oracle}.7","python-oracle",f"{oracle}.7")
            published = state_alias/"b/t/m/bun"/bun_archive/"bun"
            version_child(published,"bun",bun_release["version"])
            gate, env, calls, _ = prepare(scratch/"mixed", "de")
            preferred = version_child(Path(env["HOME"])/".local/node/bin/node", "node", "v"+node_pin)
            version_child(Path(env["SEMIO_TOOL_NODE"]).with_name("node"), "wrong-PATH-node", "v9.9.9")
            order = ("bun","node","python","uv","python-oracle")
            observed = proof["run"]("de",env,*order)
            assert observed.returncode==0 and marker in observed.stderr and b"door.runtime" not in observed.stderr, (observed.stdout,observed.stderr[-7500:])
            lines = observed.stdout.decode().splitlines()
            assert [line.split()[0] for line in lines[1:-2]]==list(order) and lines[-1]=="Laufzeit: natives Repo", lines
            assert str(published) in lines[1] and str(preferred) in lines[2], lines
            grants = proof["details"](calls)
            assert [tool for tool,_,_ in grants]==list(order) and len({grant for _,grant,_ in grants})==len(order), grants
            assert all(plan["jobs"]==1 for _,_,plan in grants)
            assert all(plan["fixedMegabytes"]==512 if tool=="uv" else 1024<=plan["fixedMegabytes"]<=2048 for tool,_,plan in grants)
            fixture.check_clean(gate,env)
            output.append({"case":"mixed-native-runtime-and-archive","fixedMB":[plan["fixedMegabytes"] for _,_,plan in grants]})

            published.unlink()
            gate, env, calls, _ = prepare(scratch/"launcher-only", "en")
            launcher_home = Path(env["SEMIO_RUNTIME_CACHE"])/"bun"/bun_archive
            version_child(launcher_home/"bun","wrong-launcher-bun",bun_release["version"])
            (launcher_home/".toolchain.json").write_text(json.dumps({"archive":bun_archive}))
            runtime_node = version_child(launcher_home/"node","node","v"+node_pin)
            version_child(Path(env["SEMIO_TOOL_NODE"]).with_name("node"),"wrong-PATH-node","v9.9.9")
            observed = proof["run"]("en",env,"bun","node")
            assert observed.returncode==1 and marker in observed.stderr and b"door.runtime" not in observed.stderr,(observed.stdout,observed.stderr[-7500:])
            assert b"missing" in observed.stdout and str(runtime_node).encode() in observed.stdout and observed.stdout.endswith(b"Runtime: native Repo\n")
            assert [tool for tool,_,_ in proof["details"](calls)]==["node"]
            fixture.check_clean(gate,env)
            output.append({"case":"warm-launcher-node-path-does-not-substitute-for-published-bun","exit":1})

            version_child(published,"bun",bun_release["version"])
            gate, env, calls, _ = prepare(scratch/"path", "en")
            path_node = version_child(Path(env["SEMIO_TOOL_NODE"]).with_name("node"),"node","v"+node_pin)
            observed = proof["run"]("en",env,"node")
            assert observed.returncode==0 and marker in observed.stderr and b"door.runtime" not in observed.stderr and str(path_node).encode() in observed.stdout, (observed.stdout,observed.stderr[-7500:])
            fixture.check_clean(gate,env)
            output.append({"case":"ambient-node-path-with-no-launcher-runtime","exit":0})

            gate, env, calls, _ = prepare(scratch/"relative-path", "en")
            env["PATH"] = "./relative:" + env["PATH"]
            observed = proof["run"]("en",env,"uv","node")
            assert marker not in observed.stderr and b"door.runtime" in observed.stderr and not calls.exists(), (observed.stdout,observed.stderr[-7500:])
            fixture.check_clean(gate,env)
            output.append({"case":"ambiguous-node-path-declines-entire-selection","exit":observed.returncode})

            gate, env, calls, _ = prepare(scratch/"inherited", "de")
            version_child(Path(env["HOME"])/".local/node/bin/node","node","v"+node_pin)
            outer = [fixture.candidate,"--repo",root,"--lang=de","capacity","run","--memory=2560","--",*proof["command"]("de","bun","node")]
            observed = subprocess.run(outer,cwd=root,env=env,capture_output=True,timeout=45)
            assert observed.returncode==0 and marker in observed.stderr and b"door.runtime" not in observed.stderr,(observed.stdout,observed.stderr[-7500:])
            facts = proof["details"](calls)
            assert [tool for tool,_,_ in facts]==["bun","node"] and facts[0][1]==facts[1][1], facts
            assert not list((gate/"queue").glob("*.json")) and not list((gate/"grants").glob("*.json"))
            output.append({"case":"runtime-probes-borrow-one-parent-booking","exit":0})

            gate, env, calls, pid_path = prepare(scratch/"cancel", "en")
            version_child(Path(env["HOME"])/".local/node/bin/node","node","v"+node_pin,slow=True)
            child = subprocess.Popen(proof["command"]("en","bun","node","uv"),cwd=root,env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
            try:
                until = time.monotonic()+35
                while (not pid_path.exists() or not pid_path.stat().st_size) and child.poll() is None and time.monotonic()<until:
                    time.sleep(.025)
                assert pid_path.exists() and pid_path.stat().st_size
                child_pid = int(pid_path.read_text())
                grant, = (json.loads(path.read_bytes()) for path in (gate/"grants").glob("*.json"))
                assert grant["operation"]=="command" and grant["pid"]==child.pid and grant["jobs"]==1, grant
                child.send_signal(signal.SIGINT)
                stdout, stderr = child.communicate(timeout=10)
                assert child.returncode==130 and not stdout and marker in stderr and b"door.runtime" not in stderr,(stdout,stderr[-7500:])
                assert [tool for tool,_,_ in proof["details"](calls)]==["bun","node"]
                try:
                    os.kill(child_pid,0)
                except ProcessLookupError:
                    pass
                else:
                    raise AssertionError(f"Unreaped Node: {child_pid}")
                fixture.check_clean(gate,env)
                output.append({"case":"cancel-during-second-runtime","exit":130})
            finally:
                if child.poll() is None:
                    child.kill()
                    child.communicate(timeout=5)
        finally:
            state_alias.unlink()
    print(json.dumps(output,indent=2))


def installed(native_only=False, shared_retained=False, ids=("bun","node","python","uv","python-oracle")):
    reports = []
    actors = [(fixture.candidate,True)] if native_only else [(fixture.predecessor,False),(fixture.candidate,True)]
    with tempfile.TemporaryDirectory(prefix="vw-",dir=generated) as scratch:
        for locale in ("en","de"):
            outputs = {}
            for actor, marked in actors:
                gate, env = fixture.prepare(Path(scratch)/f"{locale}-{marked}",locale,marked)
                env.pop("SEMIO_RUNTIME",None)
                env.update(SEMIO_SOURCE_SNAPSHOT_MODE="off", SEMIO_REPO_SOURCE_MEMO="off")
                if shared_retained and not marked:
                    env.pop("SEMIO_HOST_CAPACITY_DIRECTORY",None)
                    env["SEMIO_REPO_SOURCE_MEMO"]="on"
                invocation = [actor,"--repo",root,"--lang="+locale, "tools","verify",*ids]
                start = time.monotonic()
                child = subprocess.Popen(invocation,cwd=root,env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
                try:
                    output, err = child.communicate(timeout=240 if shared_retained and not marked else 110)
                except subprocess.TimeoutExpired:
                    child.send_signal(signal.SIGINT)
                    output, err = child.communicate(timeout=10)
                    raise AssertionError((locale,marked,output,err[-8000:]))
                assert child.returncode==0 and (marker in err,b"door.runtime" in err)==(marked,not marked), (locale,marked,output,err[-8000:])
                if marked:
                    assert err.count(probe)==len(ids)
                    fixture.check_clean(gate,env)
                outputs[marked]=output.splitlines()
                reports.append({"locale":locale,"native":marked,"milliseconds":round((time.monotonic()-start)*1000,1)})
            expected = [tool.encode() for tool in ids]
            assert [line.split()[0] for line in outputs[True][1:-2]] == expected
            assert b"Repo" in outputs[True][-1] and b"Running Bun" not in outputs[True][-1]
            if not native_only:
                assert outputs[False][:-1]==outputs[True][:-1] and b"Bun " in outputs[False][-1], outputs
            print(f"{locale} installed row checks passed",file=sys.stderr,flush=True)
    print(json.dumps(reports,indent=2))


if __name__=="__main__":
    if "--installed" in sys.argv[4:] or "--installed-native" in sys.argv[4:]:
        installed("--installed-native" in sys.argv[4:], "--shared-retained" in sys.argv[4:])
    else:
        controls()
