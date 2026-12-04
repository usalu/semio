# Dashboard Human Workflow

## Authoring and launch

The standalone first-party dashboard executable ran inside the existing `portable-pty` harness. The fixture launched a real workspace daemon and a declared project task through the dashboard command registry. The independent `vt100` model observed the child’s start marker and exact echoed input. Separate English and German form journeys supplied a required Unicode value, choice, flag, quoted arguments and environment. Both matched the supervised process’s exact retained JSON receipt. The repository launcher also ran the owned goal listing; a draft journey exercised visible confirmation and cancellation before the domain mutation.

The wider journey exposed a delivery fault. When the daemon followed a newly started task, the task’s replay-start message marked the entire dashboard as restoring. That replay completed with a task identifier, so no whole-view completion arrived to release the next queued launch. The visible draft-discard step timed out after 25 seconds while the overview still showed a live daemon connection. The dashboard now tracks historical output by session, with the whole-view attach flag reserved for attach completion. The shared daemon vectors exercise both message sequences and Ajv independently validates the actual protocol messages.

## Monitoring and cancellation

In the baseline pseudo-terminal, selecting the running task in the overview and pressing the configured Stop chord left it running after 4.13 seconds. The task controls now resolve the overview’s selected session as well as a task’s output pane. The overview footer includes the effective Stop chord on a selected pending or running task and keeps Enter and Escape available at 80 columns. In the complete macOS sweep, the English and German journeys saw the selected row update in 81–142 ms and checked the same session through the daemon’s task listing. Launch to first task output took 91–93 ms.

## Fleet visibility

The keyboard opened Fleet from the overview, selected the worker and displayed its readiness details in both languages. The real daemon consumed an isolated store record through the normal watcher. Moving the store away surfaced its unavailable state without preventing a return to the overview, and restoring the store made its current origin visible again. On the focused macOS run, the fleet overview updated in 124–137 ms, worker detail in 48–49 ms, and the unavailable notice in 997–1,030 ms. A separate public `repo fleet status --json` read reached the active fleet and returned 16 worker rows. The live fleet was read-only.

## Verification

All 38 macOS arm64 PTY journeys passed, including the draft start and discard, keyboard fleet, retained task output, and docking. The terminal laws passed 112 tests with one explicitly ignored live-store rendering check. Ajv validated the shared journey and delivery fixtures. The existing docking assertions now check the shared splitter cell, the terminal driver’s one-based pointer coordinates and the exact tab chip across preview and committed frames.

The disconnected Linux ARM64 guest ran all five focused PTY journeys against an actual kernel with a static standalone dashboard executable and the verified Linux Bun distribution. The guest exercised bilingual task authoring and cancellation, the owned repository action, chained draft tasks, and fleet viewing, source loss and recovery. The selected task exited in 116–124 ms, the first process output appeared in 81–89 ms, and the fleet overview and detail appeared in 127–128 ms and 46–95 ms. The focused run took 10.76 seconds. Native Windows PTY execution remains unverified. [Guest runner](run-linux-guest.py) · [Guest probe](linux-guest-probe.go)
