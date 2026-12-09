#!/usr/bin/env python3
"""🧪 Exercise the release entry points against deterministic fake processes."""

import os
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

TICKET = Path(__file__).parent.resolve()


def executable(path, lines):
    path.write_text("#!/bin/sh\n" + lines)
    path.chmod(0o755)


def run(entry, helpers, environment=None):
    generated = TICKET / "🗑️generated"
    generated.mkdir(exist_ok=True)
    with TemporaryDirectory(prefix="release-law-", dir=generated) as temp:
        root = Path(temp)
        ticket = root / "repo/i/i/i/i/i/i/i"
        ticket.mkdir(parents=True)
        output = ticket / "🗑️generated"
        output.mkdir()
        (output / "release-snapshot.path").write_text(f"{root}\n")
        (ticket / entry).symlink_to(TICKET / entry)
        commands = root / "bin"
        commands.mkdir()
        executable(commands / "sleep", "exit 0\n")
        for name, script in helpers.items():
            executable((ticket if name.endswith(".sh") else commands) / name, script)
        env = dict(os.environ, PATH=f"{commands}{os.pathsep}{os.environ['PATH']}")
        env.pop("RELEASE_SNAPSHOT", None)
        env.update(environment or {})
        result = subprocess.run(["sh", ticket / entry], env=env, capture_output=True, timeout=15)
        verdicts = (ticket / "🗑️generated/release-verdicts.txt").read_text()
        return result, verdicts


def check_cohort():
    helpers = {
        "repo": "exit 0\n",
        "run-release-suite.sh": "exit 0\n",
        "stop-release-server.sh": "exit 0\n",
        "run-release-independence.sh": "exit 0\n",
        "build-release-cohort-live.sh": """
kill -0 "$RELEASE_SNAPSHOT_OWNER" || exit 12
g="$(dirname "$0")/🗑️generated"
if [ "$RELEASE_COMPONENT_PROFILE" = prototype ]; then
  [ "$RELEASE_SNAPSHOT" = /snapshot/one ] || exit 19
  [ "$RELEASE_COMPONENTS" = second ] && exit "${FAIL_PROTOTYPE:-0}"
  exit 0
fi
case "$RELEASE_COMPONENTS" in
  first)
    if [ ! -e "$g/replay" ]; then
      touch "$g/replay"
      printf '/snapshot/one\n' > "$g/release-snapshot.path"
      exit 75
    fi ;;
  second) [ "${FAIL_SECOND:-0}" -eq 0 ] || exit 7 ;;
esac
[ "$RELEASE_SNAPSHOT" = /snapshot/one ]
""",
    }
    for should_fail in (False, True):
        result, verdicts = run(
            "release-under-hold.sh",
            helpers,
            {"RELEASE_COMPONENT_ORDER": "first second", "FAIL_SECOND": str(int(should_fail))},
        )
        assert "release-component first attempts=2 result=exit=0" in verdicts, verdicts
        if should_fail:
            assert result.returncode == 7, (result.stderr, verdicts)
            assert "release-component second attempts=3 result=exit=7" in verdicts, verdicts
            assert "(all components)" not in verdicts, verdicts
        else:
            assert result.returncode == 0, (result.stderr, verdicts)
            assert "release-component second attempts=1 result=exit=0" in verdicts, verdicts
            assert "prototype-component second attempts=1 result=exit=0" in verdicts, verdicts
            assert "(all components)" in verdicts, verdicts
    result, verdicts = run(
        "release-under-hold.sh", helpers, {"RELEASE_COMPONENT_ORDER": "first second", "FAIL_PROTOTYPE": "8"}
    )
    assert result.returncode == 8, (result.stderr, verdicts)
    assert "prototype-component second attempts=3 result=exit=8" in verdicts, verdicts
    assert "release-under-hold done" not in verdicts, verdicts


def check_route_verdict():
    helpers = {
        "curl": "exit 0\n",
        "stop-release-server.sh": "exit \"${FAIL_CLEANUP:-0}\"\n",
        "repo": """
case "$*" in
*'serve-play-native.ts'*)
  [ "${NO_REPLAY_LISTENER:-0}" -eq 1 ] || echo 'Standards replay listening on http://127.0.0.1:6053/'
  ;;
*' bun -- test '*)
  for index in 1 2 3 4 5; do
    if [ "${SKIP_ROUTE:-0}" -eq 1 ] && [ "$index" -eq 5 ]; then
      echo "(skip) the id route loads, draws"
    else
      echo "(pass) the id route loads, draws"
    fi
  done
  case ",$NORM_ROUTE_IDS," in
    *,en1992,*) [ "${SKIP_REMEDY:-0}" -eq 1 ] || echo '(pass) the EN 1992 remedy applies and undoes' ;;
  esac
  ;;
esac
exit 0
""",
    }
    for should_fail in (False, True):
        result, verdicts = run("run-release-suite.sh", helpers, {"SKIP_ROUTE": str(int(should_fail))})
        assert result.returncode == int(should_fail), (result.stderr, verdicts)
        assert f"release-suite done exit={int(should_fail)}" in verdicts, verdicts
    result, verdicts = run("run-release-suite.sh", helpers, {"NO_REPLAY_LISTENER": "1"})
    assert result.returncode == 1, (result.stderr, verdicts)
    assert "release-server never came up" in verdicts and "release batch" not in verdicts, verdicts
    result, verdicts = run("run-release-suite.sh", helpers, {"SKIP_REMEDY": "1"})
    assert result.returncode == 1, (result.stderr, verdicts)
    assert "release batch en1992,en1993,en1994,en1995,en1996 attempt 3 exit=1" in verdicts, verdicts
    result, verdicts = run("run-release-suite.sh", helpers, {"FAIL_CLEANUP": "1"})
    assert result.returncode == 1, (result.stderr, verdicts)


def check_native_owner():
    helpers = {
        "repo": """
case "$*" in
*'verify-norm-source-cohort.ts --hold-for '*) exit 0 ;;
*'native-exec.ts '*' components describe norm-qa --profile prototype --facet model --snapshot-root /tmp --minimum-lane-free '*)
  [ "$NATIVE_EXEC_TARGET" = workspace:components ] && [ "$SEMIO_BUILD_MODE" = prototype ]
  exit $? ;;
esac
exit 26
""",
    }
    result, verdicts = run(
        "build-release-cohort-live.sh",
        helpers,
        {"RELEASE_SNAPSHOT": "/tmp", "RELEASE_NATIVE_OWNER": "1", "RELEASE_COMPONENT_PROFILE": "prototype",
         "RELEASE_COMPONENTS": "norm-qa"},
    )
    assert result.returncode == 0, (result.stderr, verdicts)
    assert "prototype-live-build exit=0" in verdicts, verdicts


if __name__ == "__main__":
    check_cohort()
    check_route_verdict()
    check_native_owner()
    print("Release orchestration checks passed")
