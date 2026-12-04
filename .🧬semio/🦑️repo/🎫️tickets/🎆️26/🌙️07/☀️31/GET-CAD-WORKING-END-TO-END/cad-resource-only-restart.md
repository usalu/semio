# CAD resource-only restart

The previous `after-warden-137` owner ended with the uniquely identified disk preflight refusal and no compiler activity or component receipt. The restart admits only that exact terminal and command, checks the corrective source hashes and absence of both prior owners, and exclusively claims the predecessor before rechecking the evidence. It takes a fresh source snapshot; the prior snapshot reported broader source drift and does not attest the new closure.

On successful validation the producer flushes `Warm CAD owner PID <pid>; verified resource predecessor after-warden-137` before spawning Cargo. A changed predecessor after the exclusive claim refuses to spawn; the claim remains consumed.

Focused checks passed: four restart cases including the mocked pre-spawn header, seven held-source cases, and nine continuation cases. No producer, browser, or build was launched for this change.

The coordinator may invoke the producer with `--label after-disk-preflight --resource-restart-from after-warden-137`, using the matching labeled driver log and the normal repo tools entry after the disk preflight fix is verified.
