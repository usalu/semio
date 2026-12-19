# Worker status swap fails on g1-m03 and g1-m07

## Root cause
The agent runs `/usr/local/bin/repo ./📜️script.ts serve`. On these workers that link points at the native dispatcher `~/.local/bin/repo` (provisioning links the launcher only when `$LAUNCHER_BIN/repo` exists, else the command of the account). On macOS the dispatcher sees the invoked path `/usr/local/bin/repo`, finds no installation root and exits 2 with `Managed repository installation required`. launchd restarts it every 5 s (`KeepAlive/SuccessfulExit=false`), so `jobPid` is set, nothing listens and the install waits 180 s + 2 retries (about 6 min).
Evidence: the new `worker-status` file of the gate verb `repo fleet mesh call g1-m07 log` (the log of the agent) is full of that refusal; reproduced locally with a link to `~/.local/bin/repo` (same message). `identity:null` of the restored service is only the probe right after kickstart, without a wait.

## Fix (`👷️worker-status/🍎️macos/🟦️.ts`, `📜️script.ts`)
- Preflight before anything is swapped: the program is the first of `/usr/local/bin/repo`, launcher of the account, `~/.local/bin/repo` that answers `--version` with 0 (`pickWorkerStatusProgramV1`), written into the agent (`withWorkerStatusProgramV1`); none runs -> `failed` naming every refusal, running service untouched.
- Silent failure always carries `workerStatusTroubleV1`: launchctl refusals, launchd state/pid/runs/last exit code/last signal, the socket probe (new optional `probe` port, `script.ts`) and the last agent log lines written since the boot. Used by install, start, rollback and restore.
- Restore now waits for the previous service and says whether it answers.

## Tests
`🧪️lifecycle.test.ts` 9 pass (vector table `🧪️program.json` with a `/bin/sh` and a python oracle); status 8, topology 2, identity 6, activity 1, machines 6, linux 3, windows 2 pass.

## Not done
Provisioning (`🥾️provision/🐚️.sh` line ~821) still links `/usr/local/bin/repo` to the dispatcher when the launcher is absent; the lifecycle now works around it. The next ready attempt on g1-m03/g1-m07 needs the new code replicated.
