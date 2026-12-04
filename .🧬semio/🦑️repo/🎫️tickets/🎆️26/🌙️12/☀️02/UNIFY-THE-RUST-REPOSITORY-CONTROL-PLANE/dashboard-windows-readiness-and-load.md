# Windows Runtime Readiness and Dashboard Load

## Windows Runtime

The enrolled endpoint’s signed capability still advertises execution. It reports Windows worker `g1-m05` with sixteen slots, zero running jobs, no draining flag and checkout-test capability. The separate checkout replica readiness read returned no result because macOS holds shared network-volume access pending consent. Scheduler registration alone cannot settle eligibility. The local inventory found no configured Windows guest, hypervisor or PE compatibility runtime on the host. No Windows native or compatibility runtime was launched, and no remote action was submitted. [Signed readiness](🗑️generated/dashboard-load-signed-windows.jsonl) · [Local inventory](🗑️generated/dashboard-load-local-windows.json)

## Calibrated Terminal Measurement

The portable desktop workload has 128 retained task records and a saved observation of 384 fleet workers with 16 metric series columns. The store is unavailable so saved data remains labelled stale while the dashboard opens new work. A terminal notice, the first usable retained task list and the first visible saved fleet snapshot are measured independently. The independent VT100 screen model now wakes the load test on actual pseudoterminal output. The old 40 ms poll quantized all measurements, and the launcher measurement included 75 ms of intentional keystroke pacing. Timed shortcuts in this benchmark are sent as single input writes. The test also measures a 14-key burst followed by End and Home in the retained Tasks pane on the same terminal.

The baseline render rebuilt the complete task list on unchanged frames, including cursor movement and frames while another pane held focus. The deterministic native law shows the original task row replaced on an unchanged frame even though its status and contents are identical. The change retains a projection until the session catalogue, observed agent state or freshness, localized labels, task controls, viewport width or filter changes. The test also updates a session with a new exit code and requires the row to reflect it. The selected row is still tied to its session action. [Baseline native law](🗑️generated/dashboard-calibrated-task-rows-red.log) · [121 passed native laws](🗑️generated/dashboard-calibrated-task-rows.log)

## macOS Before and After

Seven alternated pairs produced fourteen language samples for each debug standalone. The dashboard binaries were `cbd4e68a1c6e795cd14a0468018b48341635f183110c57cb13c9fcf3bedcff6a` and `c6e696cc84d2b7f57f46ac3ca5d5e9dc97cbd8612f45faa337f36605f6a28ada`. The isolated fleet remained readable as saved data throughout. The measured median per action was:

| Observation | Before | After |
| --- | ---: | ---: |
| First interactive frame | 11.35 ms | 10.33 ms |
| First retained task page | 59.16 ms | 59.77 ms |
| Open saved Fleet | 83.83 ms | 83.34 ms |
| Tasks arrow burst and End | 20.94 ms | 22.58 ms |
| Tasks Home | 21.30 ms | 18.78 ms |
| Fleet arrow burst and End | 22.03 ms | 19.23 ms |
| Fleet Home | 18.49 ms | 18.59 ms |

The frame and interaction results vary by action. They do not establish a general startup or input latency gain. [Alternated PTY runs](🗑️generated/dash-lat/calibrated/alternating.log)

For sustained Tasks navigation, three additional alternating pairs ran 64 identical End/Home cycles in each language. The median dashboard process CPU time fell from 0.695 to 0.530 seconds, 23.7% lower. Median observed wall time was 2.658 seconds before and 2.686 seconds after. CPU samples were measured from the real dashboard PID and exclude daemon, PTY harness, and fixture setup time. The ordinary task in the same fixture still launched, exited through the exact stop selection, and rendered its updated receipt. [1,024 large-list keyboard events per trial and language](🗑️generated/dash-lat/calibrated/cpu.log)

The entire current macOS terminal suite passed all 56 journeys in 93.74 seconds, including the read-only agent lifecycle, the concurrent worker stop flow and reattachment. [Full macOS suite](🗑️generated/dash-lat/calibrated/journeys.log)

## Linux Runtime and Windows Build

The guarded 384-worker, 128-task load journey passed in 4.43 seconds in a real ARM64 Linux guest. First interactive frames arrived in 22.03 ms in English and 6.35 ms in German. Retained Tasks took 68.40 ms and 44.64 ms; the first saved Fleet frame took 468.07 ms and 94.00 ms. Task cursor bursts settled within 19 ms in both languages and both exact stop receipts arrived within 90 ms. Initial launch and receipt showed a 1.12-second cold English sample and 97 ms in German. The same test does not provide a Linux before-and-after performance comparison. The normal host lease was 1,024 MiB for a 768 MiB guest. The virtualizer exited zero and the kernel reported a 380,896 KiB available-memory minimum with zero OOM kills. Linux dashboard SHA-256 was `9caf6bb8eddfcbedd1436af32259f3da8b507b08dc06e45badedeb6029666072`. AMD64 Windows GNU LLVM compilation passed. [Linux host receipt](🗑️generated/dashboard-calibrated-task-rows-linux-runtime.log) · [Linux serial](🗑️generated/linux-guest/dash-linux-_dj3a7gt/serial.log) · [Windows build check](🗑️generated/dashboard-calibrated-task-rows-windows.log)

## Exact Release Agent Activity Check

An initial qualification run for sealed optimized Repo `679b007c` timed out after attaching to the task view, independent of the load change. Nine consecutive headless reruns with that exact Repo passed. A separate authenticated connection to the real daemon observed the same MCP operation’s running state and finished state with exit zero. The initial result was retained and its cause remains undetermined. [Initial run](🗑️generated/guarded-cargo-go-exec-cut/dashboard-journey.log) · [First exact retry](🗑️generated/aj/driver.log) · [Eight further retries](🗑️generated/aj/repeated-release.log) · [Transport trace](🗑️generated/aj/wire-diagnostic.log)
