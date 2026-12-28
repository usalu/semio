# Two small stages (written, NOT tested)

Nothing ran: no test, no typecheck, no Cargo, no land. Only the two Python models ran on their vectors.
B = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`. Stages are in `~/.local/share/semio/`.

## retry-signed-stage (no `after`, all bases live, no overlap)

Defect: the pool sent the same signed headers again, so the server saw the same one-time number twice (401 `replay`).

Fix:
- `B/🌐️remote-cache/🔌️keep-alive/🟦️.ts`: new request option `keepAliveResend` (function that makes the headers of the second attempt, or `false`).
- `B/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts`: the signing fetch passes that function, so every attempt is signed anew.
- `B/🌐️remote-cache/🔌️keep-alive/🚇️relay/🟦️.ts`: the relay had the same defect (it resent signed bytes). It now never resends; it answers 502 with `x-semio-relay-stale`, and the client signs and sends once more.
- `B/🌐️remote-cache/🔌️keep-alive/🧬️schema/🔣️.json`: `relay.staleHeader`, description.
- new `B/🌐️remote-cache/🛰️fleet/🪪️identity/🧪️tests/🔁️resend-signed/` (`🟦️.ts`, `🔣️.json`, `🐍️.py`).

The server check is unchanged.
Sealed transport: no such defect. Its exchange is a POST, which the pool never resends (through the relay it is a stream, also never resent). Its own clock retry happens before the inner request reaches the verifier.
Scheduler client: no such defect. It uses gRPC, not this pool, and signs per call.

After landing: the host agent that serves the relay must run the new code. An old relay with new clients still resends the same number.

Tests to run: `…/🔁️resend-signed/🟦️.ts`, `B/🌐️remote-cache/🔌️keep-alive/🧪️tests/🟦️.ts`, `…/🔌️keep-alive/🚇️relay/🧪️tests/🟦️.ts`, `…/🛰️fleet/🪪️identity/🧪️tests/🟦️.ts`, `B/🌐️remote-cache/🔐️sealed/🧪️tests/`, `B/🌐️remote-cache/🧭️peers/🧪️tests/🟦️.ts`.
Show red: run the new folder against the live sources (stage only that folder). Expected: the resend cases answer 401 with `replay` counted.

## gate-submitted-stage (`after`: b7-2-source-stage, typecheck-native-stage)

- `B/🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts` (base b7): `submitted` on every `local` outcome; upload timeout names stage, blobs, seconds; test seam `ports.phase`. The 60 s limit is unchanged.
- `…/🔬️checkout-test/🧬️schema/🔣️.json` (base b7): three texts `detail.upload-prepare|missing|write` (en, de) replace `detail.upload`.
- `B/🌐️remote-execution/🚀️offload/📜️action/🟦️.ts` (live): `onStage` also gives the blob count.
- tests: new `…/🔬️checkout-test/🧪️tests/📮️submitted/`; exact expectations updated in `🧪️tests/🟦️.ts`, `🧪️tests/🔮️need-and-wait/🟦️.ts`, `🧪️tests/🌐️scheduler/🟦️.ts`.

Meaning of `true`: the client called the scheduler with a live signal. It stays `true` also when the connection failed and nobody can prove the request arrived.

### Open: needs fast-landings (B/🚉️land was not touched)

`B/🚉️land/🛰️remote/🟦️.ts` line 72 (b7 version) builds a `local` outcome without `submitted`. With the new required field this is a type error, so a typecheck gate over land fails until that line has it. Land both together.
Land also asks several times per gate: to report "handed over" it must OR the flag over its calls.
Test fakes in `B/🚉️land/🧪️tests/🛑️fleet-circuit/🟦️.ts` (lines 94-95) may need the field too.

Readers of `CheckoutTestOutcomeV1`, who would have to pass the field on:
- `B/🚉️land/🛰️remote/🟦️.ts` (land's own result has no such field today).
- `B/🔬️test-file/🌐️remote/🟦️.ts`: copies `reason` and `detail` into `TestFileRemoteOutcomeV1`; drops the flag.
- `B/🦀️rust-change/🚦️gate/🟦️.ts`: turns it into `unavailable(reason, detail)`; drops the flag.

Tests to run: `…/📮️submitted/🟦️.ts`, `…/🔬️checkout-test/🧪️tests/🟦️.ts`, `…/🔮️need-and-wait/🟦️.ts`, `…/🌐️scheduler/🟦️.ts`, `…/🧭️another-worker/🟦️.ts`, `…/🏓️bounced-placement/🟦️.ts`, `…/⏳️queued-gate/🟦️.ts`, `…/🎯️target-platform/🟦️.ts`, `…/🛟️cas-recovery/🟦️.test.ts`, `B/🔬️test-file/🧪️tests/🌐️remote/🟦️.ts`, `B/🔬️test-file/🧪️tests/🈵️store-full/🟦️.ts`, `B/🌐️remote-execution/🚀️offload/🧪️tests/🧷️memo-root/🟦️.ts`, `B/🌐️remote-execution/🚀️offload/📜️action/🧪️tests/🟦️.ts`, `B/🦀️rust-change/🧪️tests/🟦️.ts`, `B/🚉️land/🧪️tests/🟦️.ts`, `…/🛑️fleet-circuit/🟦️.ts`.
Show red: run `📮️submitted` and the three updated tests with b7 sources but without this client: the first case has no `submitted`.

## Overlap

`stage-overlap.py` (exit 0): neither stage shares a file with unit-timeline, cargo-need, miss-class or cache-auth. gate-submitted builds on two b7 files.
