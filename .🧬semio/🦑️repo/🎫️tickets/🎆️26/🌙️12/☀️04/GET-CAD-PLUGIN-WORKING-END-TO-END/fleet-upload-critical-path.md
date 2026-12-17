# Fleet transfer on the critical path of the final crate

## Root cause
- Not a post-compile upload. The wrapper (pid 78157, `semio_hub_cad_component`, cdylib, wasm32-wasip2) never compiled: no child process, no `miss` event. Post-compile publication already goes through `shareFleetUnitV1`, which only enqueues into the spool and spawns the detached uploader (`fleet-upload`, a separate process).
- The unit is a final crate beyond the per-unit memory budget, so `awaitBeyondHostV1` (offload `🚛️beyond-host`) offers it to a larger machine. Each attempt (`offloadRustcAttemptV1`) ships all input blobs of the unit to the fleet content store (up to 32 connections, ~25 KB/s).
- This machine's identity is retired for writes: the store answers 401 on every `PUT cas/...`. The error surfaced as reason `infrastructure`, which `beyond-host` treats as retryable. Once a worker was known (`known`), the claim window extends up to the local drain time (10 min, maximum 30 min), so the wrapper repeated the failing upload every ~2-7 s: 112 `offload-local-fallback` events in `.cache/b/r/m/u/x/offload.jsonl` for pid 78157 in 9 min, all "Content store answered 401 for cas/...".
- The 507 (store full) refusal had a memo; the 401/403 refusal had none, so every unit and every retry paid the upload again.
- Fleet lookups before compile (`obtainFleetUnitV1`) are not the cause: they already have per-call timeouts and the `down`/`denied` breaker stamps (events show `remote-miss` in 23 ms). Unchanged.

## Fix
- `🗄️content`: new `onWriteDenied` hook, fired when a content write is answered 401 or 403.
- `🚀️offload/🈵️store-refusal`: `rememberFleetWriteDeniedV1`, `fleetWriteDeniedV1`, `contentDeniedStatusV1`. Memo `write-denied`, keyed by endpoint and instance.
- `🚀️offload/🟦️.ts`: `openOffloadSessionV1` declines at once with `no-credential` while the memo holds (no probe, no upload); every upload fault with status 401/403 maps to `no-credential` (non-retryable in beyond-host, so the unit falls back to the local compile immediately with the existing bilingual `beyondHost.fallback` line naming the reason).
- Schema `🚀️offload/🧬️schema/🔣️.json`: `limits.writeDeniedMemoMilliseconds` = 3600000 (same as the fleet client's `writeDeniedMilliseconds`); `reason.no-credential` text now says "that may write" / "mit Schreibrecht" (en/de).

## Tests (JSON-driven, written first)
- `🚀️offload/🧪️tests/🔐️write-denied/{🟦️.ts,🔣️.json}`: 401 and 403; independent oracle is a raw PUT to the fake store; asserts first attempt `no-credential` with status, zero further PUTs for later units, beyond-host run ends in under 5 s as `beyond-host-local` with an en/de line.
- Failed before the fix (reason `infrastructure`), 2 pass after. `offload/🧪️tests/🟦️.ts`, `⏱️timeouts`, `🚛️beyond-host`: 48 pass, 0 fail.

## Not done
- No promotion, no repo commands, no process killed. Pid 78157 keeps running old code (sealed copy) until its attempt window ends or the run is restarted; the next wrapper start picks up the fix.
- The runtime JSON copies under `fleet-status/🧬️schema/🗜️runtime` are untouched (no new reason was added).
