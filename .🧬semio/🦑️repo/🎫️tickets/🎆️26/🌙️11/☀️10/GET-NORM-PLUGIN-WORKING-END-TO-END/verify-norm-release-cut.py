#!/usr/bin/env python3
"""🧪 Exercise the fresh-cut coordinator with isolated owned-process stubs."""
import os
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

TICKET = Path(__file__).parent.resolve()
ORDER = "norm-eurocode norm norm-energy norm-eurocode-materials norm-eurocode-structural"


def script(path, body):
    path.write_text("#!/bin/sh\n" + body)
    path.chmod(0o755)


def check(**settings):
    generated = TICKET / "🗑️generated"
    generated.mkdir(exist_ok=True)
    with TemporaryDirectory(prefix="cut-law-", dir=generated) as temp:
        root = Path(temp)
        ticket = root / "repo/i/i/i/i/i/i/i"
        ticket.mkdir(parents=True)
        output = ticket / "🗑️generated"
        output.mkdir()
        cut = root / "cut"
        cut.mkdir()
        (ticket / "run-norm-release-cut.sh").symlink_to(TICKET / "run-norm-release-cut.sh")
        commands = root / "bin"
        commands.mkdir()
        script(commands / "sleep", "exit 0\n")
        script(commands / "repo", '''
case "$1" in
  *verify-norm-source-cohort.ts) [ "$2" = --hold-for ] && kill -0 "$3" && [ "$4" = "$CUT" ] || exit 21; echo held >> "$TRACE" ;;
  capacity) [ "$#" -eq 10 ] && [ "$1 $2 $3 $4 $5 $6" = 'capacity run --memory=1792 --cpu=2 -- repo' ] && [ "$8" = "$CUT" ] && [ "$9 ${10}" = 'full 6053' ] && [ "$SEMIO_OFFLOAD" = never ] || exit 22
    case "$7" in */run-grouped-norm-replay.ts) ;; *) exit 23 ;; esac
    echo browser >> "$TRACE"; echo browser-output; exit "${BROWSER_CODE:-0}" ;;
  *) exit 24 ;;
esac
''')
        script(ticket / "build-release-cohort-live.sh", '''
[ "$RELEASE_SNAPSHOT" = "$CUT" ] && [ "$RELEASE_NATIVE_OWNER" = 1 ] && kill -0 "$RELEASE_SNAPSHOT_OWNER" || exit 31
echo "$RELEASE_COMPONENT_PROFILE:$RELEASE_COMPONENTS" >> "$TRACE"
printf '%s\\n' "$RELEASE_SNAPSHOT" > "$(dirname "$0")/🗑️generated/release-snapshot.path"
if [ "${WRONG_CUT:-0}" = 1 ]; then echo /other > "$(dirname "$0")/🗑️generated/release-snapshot.path"; exit 0; fi
if [ "$RELEASE_COMPONENT_PROFILE" = release ] && [ "$RELEASE_COMPONENTS" = norm-eurocode ] && [ ! -e "$RETRY_MARK" ]; then touch "$RETRY_MARK"; exit 75; fi
if [ "$RELEASE_COMPONENT_PROFILE" = release ] && [ "$RELEASE_COMPONENTS" = norm ] && [ "${FAIL_RELEASE:-0}" = 1 ]; then exit 7; fi
if [ "$RELEASE_COMPONENT_PROFILE" = prototype ] && [ "$RELEASE_COMPONENTS" = "$ORDER" ]; then exit "${GROUP_CODE:-0}"; fi
if [ "$RELEASE_COMPONENT_PROFILE" = prototype ] && [ "$RELEASE_COMPONENTS" = norm-energy ] && [ "${FAIL_FALLBACK:-0}" = 1 ]; then exit 8; fi
exit 0
''')
        script(ticket / "run-release-independence.sh", 'echo independence >> "$TRACE"\nexit "${INDEPENDENCE_CODE:-0}"\n')
        hold = output / "HOLD-HEAVY"
        if settings.pop("existing_hold", False):
            hold.write_text("existing")
        env = dict(os.environ, PATH=f"{commands}{os.pathsep}{os.environ['PATH']}", CUT=str(cut),
                   TRACE=str(root / "trace"), RETRY_MARK=str(root / "retried"), ORDER=ORDER)
        env.update({key: str(value) for key, value in settings.items()})
        result = subprocess.run(["sh", ticket / "run-norm-release-cut.sh", cut], env=env, capture_output=True, timeout=15)
        verdict = output / "release-verdicts.txt"
        return result, (root / "trace").read_text().splitlines(), verdict.read_text() if verdict.exists() else "", hold.read_text() if hold.exists() else None, (output / "release-grouped-browser.log").read_text() if (output / "release-grouped-browser.log").exists() else None


result, trace, verdict, hold, log = check(existing_hold=True)
assert result.returncode == 0 and hold == "existing", (result, trace, verdict)
assert trace == ["held", "release:norm-eurocode", "release:norm-eurocode", *(f"release:{x}" for x in ORDER.split()[1:]), "browser", f"prototype:{ORDER}", "independence"], trace
assert "release-component norm-eurocode attempts=2 result=exit=0" in verdict and "browser-output" in log
result, trace, verdict, hold, _ = check(GROUP_CODE=7)
assert result.returncode == 0 and hold is None, (result, verdict)
assert trace[-6:] == [*(f"prototype:{x}" for x in ORDER.split()), "independence"], trace
assert "prototype-model-cohort result=exit=7" in verdict
result, trace, verdict, _, _ = check(BROWSER_CODE=9)
assert result.returncode == 9 and trace[-1] == "independence" and "release-suite grouped done exit=9" in verdict
result, trace, verdict, _, _ = check(GROUP_CODE=7, FAIL_FALLBACK=1)
assert result.returncode == 8 and "independence" not in trace and "prototype-component norm-energy attempts=3 result=exit=8" in verdict
result, trace, verdict, _, _ = check(FAIL_RELEASE=1)
assert result.returncode == 7 and "browser" not in trace and "release-component norm attempts=3 result=exit=7" in verdict
result, trace, verdict, _, _ = check(INDEPENDENCE_CODE=6)
assert result.returncode == 6 and trace[-1] == "independence"
result, trace, _, _, _ = check(WRONG_CUT=1)
assert result.returncode == 1 and "browser" not in trace and "Release snapshot changed" in result.stderr.decode()
print("Fresh-cut orchestration checks passed")
