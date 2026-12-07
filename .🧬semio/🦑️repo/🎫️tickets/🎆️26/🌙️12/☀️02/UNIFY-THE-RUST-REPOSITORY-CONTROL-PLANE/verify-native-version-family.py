'''🛠 Verify authored native archive rows through the public CLI and capacity ledger.'''
from hashlib import sha256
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
proof = runpy.run_path(str(ticket/"verify-go-native-public.py"))
fixture, generated, root, state_alias, host = (
    proof[key] for key in ("fixture", "generated", "root", "state_alias", "host")
)
marker, probe = proof["marker"], proof["probe"]
setup = root/"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧰️tool-setup"
table = json.loads((setup/"🔣️.json").read_bytes())
law = json.loads((setup/"📋️report/🧪️tests/native-version.json").read_bytes())
rows = {row["id"]: row for row in table["tools"] if row["id"] in law["selected"] and row["locate"][0].get("family") == "native"}
toolchains = json.loads(proof["toolchains"].read_bytes())


def install(row, *, slow=False, bad_hash=False):
    tool = row["id"]
    document = toolchains
    for part in row["pin"]["pointer"].strip("/").split("/")[:-1]:
        document = document[part]
    version = document["version"]
    distribution = next(item for item in document["distributions"] if item["host"] == host)
    archive = distribution["sha256"]
    home = state_alias/"b/t/m/native"/tool/version/(host+"-"+archive[:16])
    bin_directory = home/distribution["binaryDirectory"]
    bin_directory.mkdir(parents=True, exist_ok=True)
    executable = row["locate"][0]["executable"]
    expected = " ".join(row["probe"]["arguments"])
    regex = row["probe"]["pattern"].removeprefix("^")
    prefix = regex[:regex.index("(")]
    body = f'''#!/bin/sh
[ "$*" = {shlex.quote(expected)} ] || exit 78
printf '%s|%s|%s\\n' {shlex.quote(tool)} "$SEMIO_HOST_CAPACITY_GRANT" "$SEMIO_HOST_CAPACITY_PLAN" >> "$SEMIO_VERSION_PROBE_CALLS"
'''
    if slow:
        body += '''printf '%s\\n' "$$" > "$SEMIO_VERSION_PROBE_PID"
while :; do /bin/sleep 1; done
'''
    else:
        body += f"printf '%s\\n' {shlex.quote(prefix + version + ' fixture Größe')} >&2\n"
    hashes = {}
    for name in distribution["binaries"]:
        path = bin_directory/name
        path.write_text(body if name==executable else "#!/bin/sh\nexit 79\n")
        path.chmod(0o755)
        hashes[path.relative_to(home).as_posix()] = sha256(path.read_bytes()).hexdigest()
    if bad_hash:
        hashes[next(iter(hashes))] = "0"*64
    (home/".toolchain.json").write_text(json.dumps({"owner":"workspace:native-tools","identity":f"{tool}:{version}:{host}:{archive}","files":hashes}))


def prepare(scope, locale):
    gate, env = proof["configure"](scope, locale, True, True)
    calls, pid = scope/"calls", scope/"pid"
    env.update(SEMIO_VERSION_PROBE_CALLS=str(calls), SEMIO_VERSION_PROBE_PID=str(pid))
    for tool in rows:
        key = "SEMIO_TOOL_"+tool.upper().replace("-","_")
        env[key]=env["SEMIO_TOOL_GO"]
    return gate, env, calls, pid


def command(locale, *ids):
    return [fixture.candidate, "--repo", root, "--lang="+locale, "tools", "verify", *ids]


def run(locale, env, *ids):
    return subprocess.run(command(locale,*ids),cwd=root,env=env,capture_output=True,timeout=60)


def details(calls):
    result=[]
    for line in calls.read_text().splitlines():
        tool, grant, wire = line.split("|")
        result.append((tool, grant, json.loads(wire)))
    return result


def main():
    report = []
    with tempfile.TemporaryDirectory(prefix="vs-", dir=generated) as scratch:
        scratch = Path(scratch)
        scoped = scratch/"state"
        scoped.mkdir()
        state_alias.symlink_to(scoped, target_is_directory=True)
        try:
            dependency = scoped/"b/d/m"
            dependency.mkdir(parents=True)
            (dependency/"j").symlink_to((root/"node_modules").resolve().parent.parent, target_is_directory=True)
            for row in rows.values():
                install(row)
            order = ("ninja","go","cargo-nextest","cmake","uv","cargo-llvm-cov","go")
            gate, env, calls, _ = prepare(scratch/"ordered", "de")
            actual = run("de", env, *order)
            assert actual.returncode == 0 and b"door.runtime" not in actual.stderr and marker in actual.stderr, (actual.stdout,actual.stderr[-8000:])
            lines = actual.stdout.decode().splitlines()
            assert [line.split()[0] for line in lines[1:-2]] == list(order)
            assert lines[-1] == "Laufzeit: natives Repo"
            actual_grants = details(calls)
            assert [tool for tool,_,_ in actual_grants] == list(order)
            assert len({grant for _,grant,_ in actual_grants}) == len(order), actual_grants
            for tool, grant, plan in actual_grants:
                assert grant == plan["id"] and plan["jobs"] == 1, (tool,plan)
                if tool in {"go","uv"}:
                    assert plan["fixedMegabytes"] == 512, (tool,plan)
                else:
                    assert 1024 <= plan["fixedMegabytes"] <= 2048, (tool,plan)
            assert actual.stderr.count(probe) == len(order)
            fixture.check_clean(gate, env)
            report.append({"case":"ordered-six-native-archives", "grants":[[tool,plan["fixedMegabytes"]] for tool,_,plan in actual_grants]})

            install(rows["uv"], bad_hash=True)
            gate, env, calls, _ = prepare(scratch/"drift", "en")
            actual = run("en", env, "uv", "ninja")
            assert actual.returncode == 1 and marker in actual.stderr and b"door.runtime" not in actual.stderr, (actual.stdout,actual.stderr[-8000:])
            assert b"missing" in actual.stdout and actual.stdout.endswith(b"Runtime: native Repo\n")
            assert [tool for tool,_,_ in details(calls)] == ["ninja"]
            fixture.check_clean(gate, env)
            report.append({"case":"one bad receipt does not suppress later rows","exit":actual.returncode})

            gate, env, calls, _ = prepare(scratch/"mixed", "en")
            actual = run("en", env, "ninja", "bazel")
            assert marker not in actual.stderr and not calls.exists(), (actual.stdout,actual.stderr[-8000:])
            assert b"door.runtime" in actual.stderr
            fixture.check_clean(gate, env)
            report.append({"case":"mixed family enters retained owner before any archive observation","exit":actual.returncode})

            install(rows["uv"])
            install(rows["cargo-llvm-cov"], slow=True)
            gate, env, calls, pid = prepare(scratch/"cancel", "en")
            child = subprocess.Popen(command("en","ninja","cargo-llvm-cov","uv"),cwd=root,env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
            try:
                until = time.monotonic()+35
                while (not pid.exists() or pid.stat().st_size==0) and child.poll() is None and time.monotonic()<until:
                    time.sleep(.025)
                assert pid.is_file() and pid.stat().st_size, child.poll()
                child_pid = int(pid.read_text())
                grant, = (json.loads(path.read_bytes()) for path in (gate/"grants").glob("*.json"))
                assert grant["operation"] == "command" and grant["pid"] == child.pid and 1024 <= grant["reservedMegabytes"] <= 2048, grant
                child.send_signal(signal.SIGINT)
                out, err = child.communicate(timeout=10)
                assert child.returncode == 130 and not out and marker in err and b"door.runtime" not in err, (out,err[-8000:])
                assert [tool for tool,_,_ in details(calls)] == ["ninja", "cargo-llvm-cov"]
                try:
                    os.kill(child_pid, 0)
                except ProcessLookupError:
                    pass
                else:
                    raise AssertionError(f"Unreaped version child: {child_pid}")
                fixture.check_clean(gate, env)
                report.append({"case":"SIGINT reaps second child and skips third probe","exit":130})
            finally:
                if child.poll() is None:
                    child.kill()
                    child.communicate(timeout=5)
        finally:
            state_alias.unlink()
    print(json.dumps(report,indent=2))


def compare_installed():
    results = []
    with tempfile.TemporaryDirectory(prefix="vi-", dir=generated) as scratch:
        scratch = Path(scratch)
        for locale in ("en", "de"):
            reports = {}
            for actor, marked in ((fixture.predecessor, False), (fixture.candidate, True)):
                gate, env = fixture.prepare(scratch/f"{locale}-{marked}", locale, marked)
                env.pop("SEMIO_RUNTIME", None)
                invocation = [actor,"--repo",root,"--lang="+locale,"tools","verify",*rows]
                started = time.monotonic()
                child = subprocess.Popen(invocation,cwd=root,env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
                try:
                    stdout, stderr = child.communicate(timeout=100)
                except subprocess.TimeoutExpired:
                    child.send_signal(signal.SIGINT)
                    stdout, stderr = child.communicate(timeout=10)
                    raise AssertionError((locale,marked,stdout,stderr[-8000:]))
                observed = subprocess.CompletedProcess(invocation,child.returncode,stdout,stderr)
                assert observed.returncode == 0, (locale,marked,observed.stdout,observed.stderr[-8000:])
                assert (marker in observed.stderr, b"door.runtime" in observed.stderr) == (marked, not marked)
                if marked:
                    assert observed.stderr.count(probe) == len(rows)
                    fixture.check_clean(gate, env)
                reports[marked] = observed.stdout.splitlines()
                results.append({"language":locale,"native":marked,"elapsedMs":round((time.monotonic()-started)*1000,1)})
            assert reports[False][:-1] == reports[True][:-1], (locale,reports)
            assert b"Bun " in reports[False][-1] and b"Repo" in reports[True][-1], (locale,reports)
    print(json.dumps(results,indent=2))


if __name__ == "__main__":
    if "--installed" in sys.argv[4:]:
        compare_installed()
    else:
        main()
