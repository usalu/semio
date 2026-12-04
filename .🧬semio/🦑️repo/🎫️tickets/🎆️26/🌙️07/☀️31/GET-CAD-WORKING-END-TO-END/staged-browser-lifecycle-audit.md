# Staged Browser Lifecycle Audit

The first `2216a48900a2` child History attempt verified its staged component and descriptor parity, then the manual fallback guard terminated its process group at 2636 MiB RSS with 5234 MiB available. The only recorded journey verdict was closed-page failure; no History step reached a PASS.

The retry reached the Building tree selection, guest-selected ID, Inspection position, Dislocate activation and gumball drag; the closed-page exception occurred in the drag release cleanup before any History, overwrite or archive assertion. Its separate example probe reached startup Ready and the panel, but failed on a keyboard press with page/context/browser closed before any command/switch result; its recorded faults were empty. The retry output itself does not identify a browser termination signal.

A subsequent `repo capacity status --lang=en` reported the latest Warden action as cancellation of unadmitted browser driver PID 90438 at 1631 MiB, host available 4211 MiB, guard headroom 5194 MiB. The truncated `cad-journ...` command may be a subsequent broad journey, so it does not prove which isolated probe was stopped. This is separate from the fallback script’s own 3584 MiB limit. The status exposes only the latest Warden action and does not by itself identify both individual probe PIDs.

For the next run, `CAD_BROWSER_LIFECYCLE_TRACE=1` enables timestamped driver PID, browser launch/disconnect and explicit close, context and page close/crash, and step begin/end logs in the ticket journey kit. Set `DEBUG=pw:browser` in the environment before launching Bun to obtain Playwright’s child process PID and exit code/signal. These diagnostics are off by default and do not install signal handlers or change launch behavior. `/usr/bin/timeout` is the resolved timeout executable. The permitted follow-up is the existing guarded or genuinely capacity-admitted sequence, never a competing browser.

The resolved `/usr/bin/timeout` reports BSD-style usage (including `-v` and `-p`) rather than a GNU `--version`; the existing runner supplies 500 seconds without a verbose termination witness. The opt-in lifecycle instrumentation passed Bun transpilation under a 256 MiB capacity reservation.


## Admitted server startup retry

The next run acquired 3,072 MiB at 7,099 MiB host availability. It exited before launching Chromium because its first readiness request returned HTTP 000 and its server log was empty. The outer shell could grep the previous ready line before the background child opened its redirect. Both server-start paths now truncate their logs synchronously before spawning. Both scripts pass shell syntax checks. The retry uses the same component and admission with fresh lifecycle and served-component evidence.
