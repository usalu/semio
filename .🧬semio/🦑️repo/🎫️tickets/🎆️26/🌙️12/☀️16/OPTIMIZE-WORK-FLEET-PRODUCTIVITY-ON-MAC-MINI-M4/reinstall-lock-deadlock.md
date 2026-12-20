# Reinstall lock self-deadlock

## Implementation
`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission/` (crate `semio-framework-repo-cli-build-request`): `🔁️reinstall/🦀️.rs` (door `guard`, messages), `🔁️reinstall/✈️flight/🦀️.rs` (lock `single_flight`), policy `🧬️schema/🔁️reinstall.json`.
`repo run repo-mcp:install` is the one caller that queues on `reinstall.lock` (flock, record `{pid, nonce}`). The holder runs the install as its own child with `SEMIO_REPO_INSTALL_FLIGHT=<nonce>`; the child is exempt only when nonce and live-ancestor holder pid both match (`proven`). Every other caller, a detached heal flight included, queues up to `maximumWaitSeconds` = 3600.

## Root cause
The exemption was the only protection. Any `repo run repo-mcp:install` below the holder that lacks a provable marker (env scrubbed by an intermediate launcher, hand-off `exec` into an older generation binary that predates the nonce proof, a record unreadable at that instant) fell into the generic waiter and waited for the lock its own ancestor held. Nothing detected it: the waiter only said "Waiting ..." and, after `stallSeconds`, a STALLED line, but never refused; a gone holder with a surviving lock-fd holder and a stuck holder both ran into the 3600 s bound. The lock record was cleared by straight-line code only, so a panic left a stale record. Evidence on g1-server: current holder 51600 correctly passes the nonce to its install child 17967 and bun 17990, so the marker path works when intact; `reinstall.log` holds 926 "Waiting" lines of flights queued behind holders.

## Fix
- (a) Exemption unchanged (nonce + ancestor), and a holder that is an ancestor without a valid marker is no longer waited for (see b). Heal flights already never start while the lock is held (`try_owned`).
- (b) New `refusal` in the waiter loop, checked on every poll, returns typed EN/DE `Outcome::Refused` naming the holder pid, exit `refusedExitCode` 75: holder is an ancestor of the waiter (ANCESTOR), holder process gone while a survivor keeps the lock (GONE), holder tree idle (fresh progress record, no CPU, not queued for capacity) for `stuckSeconds` 900 (STUCK). Probe is injected (`Presence`), real one uses `process_identity::observe_ancestor` / `process_is_absent`.
- (c) `Held` drop guard clears the record and unlocks on every exit path including panic.

## Tests (`cargo test --lib`, admission crate): 54 passed, 0 failed
New: `the_refusal_cases_of_the_vectors_name_the_holder_or_keep_waiting` (language-agnostic oracle `refusalCases` in `🧪️tests/🔁️reinstall/🔣️.json`: none, ancestor, gone, progressing, stuck at 900, 899 waits, queued, no record), `a_waiter_that_is_a_descendant_of_the_holder_is_refused_at_once_instead_of_waiting`, `the_flight_is_released_and_its_record_cleared_even_when_the_install_panics`. Existing child-exemption tests (`proven`) unchanged and green.
