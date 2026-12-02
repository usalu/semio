# Admission Outside Preview And Browser Work

The current preview and Firefox launchers put the Bun `wait-for-command.ts` process outside `repo capacity run`. A future run can instead use the ticket-local `guard-admitted-command.py` as the small terminal-status supervisor, put the admission command outside the actual Vite or Firefox worker, and retain the existing `wait_for_terminal` function and signal traps. The guard writes `SEMIO_ADMISSION_STATUS_FILE` only after the capacity process really exits, returns its exit code including a refusal before spawn, and forwards SIGINT and SIGTERM to it. It removes its status-file variable from the child environment. The capacity source verifies the live grant before spawning and passes its environment to the child; its signal path terminates the owned child tree.

For `serve-6022.sh`, a future inactive-script edit would replace only the guarded command line inside the loop with:

```zsh
SEMIO_ADMISSION_STATUS_FILE="$terminal_file" SEMIO_SCHEDULER_DIRECTORY=${SEMIO_SCHEDULER_DIRECTORY:-$G/preview-scheduler} python3 "$T/guard-admitted-command.py" repo capacity run --memory=1200 --cpu=1 -- "$B" node_modules/vite/bin/vite.js --force --mode prototype --config "$R/✏️s/🧑‍💻dev/🎭️variants/🏭️process/🏗️builder/🌐️vite/🟦️.ts" --configLoader native --host 127.0.0.1 --port 6022 --strictPort >> "$G/serve-6022.txt" 2>&1 &
```

For `run-forest-render.sh`, replace its corresponding launch line with:

```zsh
SEMIO_ADMISSION_STATUS_FILE="$terminal_file" LIVE_LOG="$G/$TAG-live.txt" python3 "$T/guard-admitted-command.py" repo capacity run --memory=${BROWSER_MEMORY:-2600} --cpu=1 -- "$B" "$T/verify-process-firefox-bidi.ts" > "$G/$TAG-out.txt" 2>&1 &
```

Leave each existing `runner=$!`, `wait_for_terminal`, cleanup, retry loop and trap in place. The outer supervisor is still an unadmitted small Python process; current warden kind patterns do not classify Python as a heavy subject, but its own footprint remains unmanaged. The Bun Vite or Firefox worker and its descendants are inside the capacity tree. This design does not rely on an inner Bun waiter or double-forward a signal through one.

Mock tests passed admitted success and failure, refusal before child spawn, grant-environment propagation, an outer failure after child success, both forwarded termination signals, and suspension/resumption of either capacity or supervisor. A shell-only variant was rejected because zsh returned the stopped-job status after resumption rather than the true terminal exit. These mocks exercise the real Python supervisor and `wait_for_terminal` with a mock capacity process, not the live warden or Firefox; verify actual ledger attribution on a future run. Neither active launcher was edited or restarted.

## Live Verification

The two launcher lines were applied and parsed. A later repeat of the mock suite passed after adding Windows console-interrupt handling. The Windows branch has no live execution result on this Mac.

The original archive command had waited more than nine minutes without Firefox starting. I cancelled that exact waiting capacity request, kept its configured retry, stopped the original owned preview, and started the guarded replacement while the browser refresh marker held navigation. The replacement passed all four hub checks at 10:47 CET against the unchanged cut8 pair. The live process chain was Zsh 58553, Python guard 58563, repo capacity 58567 and Vite listener 65227. The recorded ledger had one 1,200 MB grant for the preview and no retained unadmitted ancestor claim. The first archive request requeued after its configured delay.
