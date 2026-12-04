# Warden Planning Recovery

The observed planning capture exited with SIGTERM after a Warden danger/compressed cancellation. The existing typed retry in native-build/🟦️.ts:459 is entered only after planning, while compiler input custody is held. It is not a suitable planning retry because it cannot re-admit the compiler grant.

Planning capture uses runOwnedCommand; its child PID is known inside owned-execution/🟦️.ts:134–136, but OwnedCommandFailure does not retain it. The diagnostic at line 235 is formatted text, not typed cancellation evidence. Therefore matching a SIGTERM to an arbitrary descendant cancellation cannot establish causation.

A safe repair needs a typed cancellation attributed to the actual spawned PID and its start time, propagated after command and stream cleanup to an outer bounded Warden retry which releases the old admission before calm waiting, then reacquires admission and repeats lock and source admission. It must reject ordinary SIGTERM, stale or unrelated Warden records, explicit cancellation, and cleanup failures. Existing generic Warden retry already supplies bounded, pressure-specific wait behavior; the compiler capture retry supplies source recheck laws but is at the wrong scope. This crosses owned-execution and repository admission ownership and was not edited without coordination.

The repository build wrapper uses withScriptInvocationCapacityReadyV1, which only waits for an inherited resident frame (routing/📥️invocation/🏃️process/🟦️.ts:502–516). Retrying inside the repository Cargo plan would leave that original frame and memory grant in place. The restart must be owned above that invocation frame; no local retry was implemented. The original source and resolver lock should be re-admitted in the new invocation.
