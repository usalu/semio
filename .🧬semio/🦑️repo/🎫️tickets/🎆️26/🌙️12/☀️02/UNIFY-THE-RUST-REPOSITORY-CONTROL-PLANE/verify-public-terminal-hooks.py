"""🐳 Run the configured terminal hooks through the public gate with private state and process witnesses."""

import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile


root = Path.cwd()
repo = Path(sys.argv[1]).resolve(strict=True)
scratch_parent = Path(sys.argv[2]).resolve(strict=True)
fixture_grant = sys.argv[3:] == ["--fixture-grant"]
if sys.argv[3:] and not fixture_grant:
    raise ValueError("Expected --fixture-grant or no additional arguments")
configuration = json.loads((root / ".devcontainer/devcontainer.json").read_text())
cache = Path.home() / "Library/Caches" if sys.platform == "darwin" else Path(os.environ.get("XDG_CACHE_HOME", Path.home() / ".cache"))
gate = Path(os.environ.get("SEMIO_HOST_CAPACITY_DIRECTORY", cache / "semio/host-capacity")).resolve()
assert gate.is_dir()

with tempfile.TemporaryDirectory(prefix="dh-", dir=scratch_parent) as temp:
    scratch = Path(temp)
    home = scratch / "home"
    commands = scratch / "bin"
    home.mkdir()
    commands.mkdir()
    trace = scratch / "commands"
    (home / ".claude.json").write_text('{"terminalHookProof":true}\n')
    for name in ("sudo", "Xvfb", "git"):
        command = commands / name
        command.write_text("""#!/bin/sh
name=${0##*/}
if [ "$name" = git ]; then
    case "$1 ${2-}" in
        'config --global') ;;
        *) exec /usr/bin/git "$@" ;;
    esac
fi
case "$name $1" in
    'sudo -n'|'Xvfb :394'|'git config') ;;
    *) exit 99 ;;
esac
printf '%s|%s|%s\n' "$name" "$PWD" "$*" >>"$SEMIO_LIFECYCLE_WITNESS"
if [ "$name" = sudo ] && [ "${2-}" = tee ]; then /bin/cat >/dev/null; fi
""")
        command.chmod(0o700)
    environment = {
        **os.environ,
        "HOME": str(home),
        "XDG_CONFIG_HOME": str(home / ".config"),
        "SEMIO_HOST_CAPACITY_DIRECTORY": str(gate),
        "SEMIO_LIFECYCLE_WITNESS": str(trace),
        "SEMIO_POST_ATTACH_SKIP_TOOL_INSTALL": "1",
        "DEVCONTAINER": "true",
        "DISPLAY": ":394",
        "USER": "vscode",
        "PATH": str(commands) + os.pathsep + os.environ["PATH"],
    }
    for key in ("SEMIO_SCRIPT_PROCESS_INVOCATION", "SEMIO_HOST_CAPACITY_GRANT", "SEMIO_HOST_CAPACITY_PLAN",
                "SEMIO_HOST_CAPACITY", "SEMIO_SOURCE_SNAPSHOT", "SEMIO_SOURCE_SNAPSHOT_MODE",
                "SEMIO_BUILD_GRAPH_POLICY", "SEMIO_BUILD_GRAPH_PATH", "SEMIO_BUILD_GRAPH_DIGEST"):
        environment.pop(key, None)

    def run(stage, marker):
        executable, *arguments = configuration[stage]
        assert executable == "repo"
        capture = scratch / (stage + ".log")
        with capture.open("w+") as output:
            command = [repo, "--lang=en", *arguments]
            if fixture_grant:
                command = [repo, "--lang=en", "tools", "exec", "--light", "bun", "--",
                           Path(__file__).with_name("verify-terminal-hook-test-grant.ts"), repo, scratch / "gate", *arguments]
            process = subprocess.Popen(command, cwd=root, env=environment,
                                       stdin=subprocess.DEVNULL, stdout=output, stderr=output, start_new_session=True)
            print(f"{stage} PID {process.pid}", flush=True)
            try:
                status = process.wait(timeout=780)
            except BaseException:
                if process.poll() is None:
                    os.killpg(process.pid, signal.SIGINT)
                    try:
                        process.wait(timeout=20)
                    except subprocess.TimeoutExpired:
                        os.killpg(process.pid, signal.SIGTERM)
                        process.wait(timeout=10)
                raise
            finally:
                output.seek(0)
                log = output.read()
                print(log, end="", flush=True)
        assert status == 0 and marker in log
        if fixture_grant:
            assert "SEMIO_TEST_TERMINAL_HOOK_GRANT 768" in log
        assert "graph-plan" not in log and "Graph plan" not in log

    run("postStartCommand", "Environment ready.")
    run("postAttachCommand", "Post-attach setup complete.")
    auth = home / ".claude.json"
    assert auth.is_symlink() and json.loads(auth.read_text()) == {"terminalHookProof": True}
    tools = trace.read_text().splitlines()
    assert any(line.startswith(f"sudo|{root}|-n chown -R vscode:vscode") for line in tools)
    assert any(line == f"sudo|{root}|-n fc-cache -f" for line in tools)
    assert any(line.startswith(f"Xvfb|{root}|:394") for line in tools)
    assert any(line == f"git|{root}|config --global --add safe.directory {root}" for line in tools)
    print("SEMIO_PUBLIC_DEVCONTAINER_TERMINAL_HOOKS_PASS", flush=True)
