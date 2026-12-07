'''🎭 Checks the public Chromium report against the installed Playwright and exercises active cancellation.'''
import json
import os
from pathlib import Path
import runpy
import signal
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True
ticket = Path(__file__).resolve().parent
runtime = runpy.run_path(str(ticket / "verify-native-runtime-versions.py"))
fixture, generated, root, marker, bun_archive = (
    runtime[key] for key in ("fixture", "generated", "root", "marker", "bun_archive")
)
probe = b"tools.verify.native-chromium.probe"
table = runtime["proof"]["table"]
row = next(row for row in table["tools"] if row["id"] == "chromium")
rule = row["pin"]
package = next(parent / rule["package"] for parent in (root / "node_modules" / rule["from"]).resolve().parents
               if (parent / rule["package"] / "package.json").is_file())
pin = next(item[rule["field"]] for item in json.loads((package / rule["file"]).read_bytes())["browsers"]
           if item["name"] == rule["where"]["name"])
location = root / ".🧬semio" / "🦑️repo" / "⚡️cache" / "tools" / "ms-playwright" / f"chromium-{pin}"


def command(program, locale):
    return [program, "--repo", root, "--lang=" + locale, "tools", "verify", "chromium"]


def check(locale, scope, missing, actors):
    outputs = {}
    for candidate in actors:
        executable = fixture.candidate if candidate else fixture.predecessor
        gate, env = fixture.prepare(scope / f"{locale}-{missing}-{candidate}", locale, candidate)
        env.pop("SEMIO_RUNTIME", None)
        env.pop("PLAYWRIGHT_BROWSERS_PATH", None)
        env.update(SEMIO_SOURCE_SNAPSHOT_MODE="off", SEMIO_REPO_SOURCE_MEMO="on")
        if missing:
            env["PLAYWRIGHT_BROWSERS_PATH"] = str(scope / "empty-browser-cache")
        if not candidate:
            env.pop("SEMIO_HOST_CAPACITY_DIRECTORY", None)
        with subprocess.Popen(command(executable, locale), cwd=root, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as child:
            try:
                stdout, stderr = child.communicate(timeout=180)
            except subprocess.TimeoutExpired:
                child.send_signal(signal.SIGINT)
                stdout, stderr = child.communicate(timeout=10)
                raise AssertionError((locale, candidate, missing, stdout, stderr[-7500:])) from None
        assert child.returncode == int(missing), (stdout, stderr[-7500:])
        lines = stdout.decode().splitlines()
        assert lines[1].split()[:3] == ["chromium", pin, "-" if missing else pin], lines
        assert lines[1].endswith("-" if missing else str(location)), lines
        assert (probe in stderr, marker in stderr) == (candidate, candidate), stderr[-7500:]
        if candidate:
            assert b"door.runtime" not in stderr
            fixture.check_clean(gate, env)
        outputs[candidate] = lines[:-1]
    if len(actors) == 2:
        assert outputs[True] == outputs[False], outputs
    result = "matches the retained report" if len(actors) == 2 else "native report" if actors[0] else "retained report"
    print(f"{locale} {'missing' if missing else 'installed'} Chromium {pin} {result}", flush=True)


def cancellation(scope, default_group=False):
    if os.name == "nt":
        return
    scoped = scope / "state"
    scoped.mkdir()
    state_alias = ticket / ("dv" if default_group else "cv")
    state_alias.symlink_to(scoped, target_is_directory=True)
    try:
        dependency = scoped / "b/d/m"
        dependency.mkdir(parents=True)
        (dependency / "j").symlink_to((root / "node_modules").resolve().parent.parent, target_is_directory=True)
        cancelled_run = scope / "cancel"
        gate, env = fixture.prepare(cancelled_run, "en", True)
        env.pop("SEMIO_RUNTIME", None)
        pid_file = cancelled_run / "pid"
        env.update(SEMIO_MACHINE_STATE_DIRECTORY=str(state_alias), SEMIO_RUNTIME_CACHE=str(cancelled_run / "rt"),
                   SEMIO_RUNTIME_MIRROR="http://127.0.0.1:1", SEMIO_FLEET_FETCH="off",
                   SEMIO_VERSION_PROBE_PID=str(pid_file))
        home = Path(env["SEMIO_RUNTIME_CACHE"]) / "bun" / bun_archive
        home.mkdir(parents=True, exist_ok=True)
        (home / ".toolchain.json").write_text(json.dumps({"archive": bun_archive}))
        program = home / "bun"
        program.write_text('''#!/bin/sh
[ "$1" = --eval ] && [ "$3" = -- ] || exit 78
case "$4" in */lib/coreBundle.js) ;; *) exit 79 ;; esac
[ -n "$SEMIO_HOST_CAPACITY_GRANT" ] || exit 80
printf '%s\n' "$$" > "$SEMIO_VERSION_PROBE_PID"
while :; do /bin/sleep 1; done
''')
        program.chmod(0o755)
        arguments = command(fixture.candidate, "en")
        if default_group:
            arguments.pop()
        child = subprocess.Popen(arguments, cwd=root, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        try:
            deadline = time.monotonic() + (120 if default_group else 35)
            while (not pid_file.exists() or not pid_file.stat().st_size) and child.poll() is None and time.monotonic() < deadline:
                time.sleep(.025)
            assert pid_file.exists() and pid_file.stat().st_size, child.poll()
            pid = int(pid_file.read_text())
            grant, = (json.loads(path.read_bytes()) for path in (gate / "grants").glob("*.json"))
            assert grant["operation"] == "command" and grant["pid"] == child.pid and grant["jobs"] == 1, grant
            child.send_signal(signal.SIGINT)
            stdout, stderr = child.communicate(timeout=10)
            assert child.returncode == 130 and not stdout and probe in stderr and b"door.runtime" not in stderr, (stdout, stderr[-7500:])
            try:
                os.kill(pid, 0)
            except ProcessLookupError:
                pass
            else:
                raise AssertionError(f"Unreaped Chromium bridge child: {pid}")
            fixture.check_clean(gate, env)
            print("SIGINT during the Chromium probe reaped the child and cleared its grant", flush=True)
        finally:
            if child.poll() is None:
                child.kill()
                child.communicate(timeout=5)
    finally:
        state_alias.unlink()


if __name__ == "__main__":
    options = sys.argv[4:]
    actors = (False,) if "--retained-only" in options else (True,) if "--native-only" in options else (True, False)
    with tempfile.TemporaryDirectory(prefix="ch-", dir=generated) as scratch:
        scope = Path(scratch)
        if "--default-cancel-only" in options:
            cancellation(scope, default_group=True)
            sys.exit(0)
        for locale in ("en", "de"):
            for missing in (False, True):
                check(locale, scope, missing, actors)
        if True in actors:
            cancellation(scope)
