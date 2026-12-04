# Dashboard Cancellation Receipt

The maintained English and German pseudo-terminal journey starts an ordinary declared task through the dashboard launcher, sends a distinctive input and observes its acknowledgement. The Stop shortcut interrupts that task. The fixture writes a terminal receipt containing the acknowledged input before exiting with code 23. The native terminal must display both the receipt and the localized exit code.

A fresh view reattaches to the same isolated workspace and replays the receipt. The journey stops the isolated daemon, verifies the exact receipt line and recorded exit while the daemon is offline, then reopens the dashboard and repeats the checks through a restarted daemon. The command-line session list independently verifies the same session identifier, start time, end time and exit code throughout. The retained task list contains exactly one matching task.

The macOS standalone executable `1978740944aa9c4cb5080c4eebf186cb69341088751e076ad27561e635ad85ad` passed the focused journey. The English and German cancellation receipts appeared in 130 and 135 ms. The already-running daemon replayed them after 138 and 129 ms from opening the fresh view. Reopening with a restarted daemon took 135 and 124 ms respectively. The third-party terminal driver and screen model observed the actual render, and Ajv validated the language-neutral fixture with the existing source-contract suite. The retained event and replay behavior passed the new checks.

The full macOS dashboard journey suite passed all 47 tests in 142.79 seconds. The new restart and receipt journey was exercised on macOS. Its Linux and Windows PTY runs remain unverified.

## Linux ARM64 and Windows fixture

The Linux standalone and PTY suite cross-compiled for ARM64 musl from the current source. The standalone SHA-256 is `91ebc0ffadfd634c2de95d281fc3ac0f7ed6862f073b484b8844a549a20a6805`. The 47-journey test executable is `8d52c5dfb549afc7a45c5e904b7b56670db31fb8ae80cd673bf9c14b64b28e25`. An independent ELF check verified both architecture markers and the guest Bun archive matched the authored launcher digest. The Windows GNU test target passed its compile check, including the same terminal receipt case.

The journey harness now resolves on-disk script and width fixtures from the runtime repository root, including the short relocated guest fixture path. The disconnected guest runner prepares one private boot directory per run. It mounts native `devpts`, exposes the BusyBox process liveness applet, and reports live test output through the serial console. The full invocation must finish all 47 tests with no filters within a bounded deadline. [Linux guest runner](run-linux-guest.py) · [Guest probe](linux-guest-probe.go)

The Windows readiness verifier independently authenticated the published execution service with this checkout's enrolled role. It found no Ready Windows worker. The only observed Windows worker, `g1-m05`, was working in dependencies on attempt 198. No Windows task was submitted. [Read-only Windows verifier](verify-enrolled-windows.mjs)

The actual Linux suite remains queued. The verified recovery frontend submitted it through the public host scheduler with 1,280 MiB reserved for a 1,024 MiB sequential guest. The process first waited for the scheduler writer, then passed the 300-second normal admission wait limit under persistent memory pressure and earlier managed requests. At 04:05 Berlin the request was still live and the guest had not booted. The software and fixture compile checks above do not establish native PTY behavior. The separately authenticated readiness inventory had no ready Linux checkout peer.

The earlier guest admission process later disappeared without a guest serial marker or an admitted payload. A fresh signed readiness read during the task-group work still returned zero eligible Linux checkout peers. The older Linux receipt check remains without a runtime result.
