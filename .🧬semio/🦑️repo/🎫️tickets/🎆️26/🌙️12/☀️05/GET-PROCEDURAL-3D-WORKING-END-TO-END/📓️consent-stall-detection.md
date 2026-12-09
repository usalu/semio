# Consent stall detection for native child trees

Follows section 10 of `📓️graph-service-outages.md`. While a macOS Files & Folders consent dialog is pending, any `access(R_OK|W_OK)` below `~/Documents` blocks in the kernel and no signal ends it. Our own code no longer calls `access`, but cargo/rustc/clang/bun children do, so a `cargo install trunk` parked at 0 % CPU for 30+ minutes while the client printed `still running after N s` forever (the process watchdog never fired: the parent is alive, the heartbeat is the runner's own output).

## Design

1. **Rule** (pure, schema first): a native child tree that does no work for `noProgressMilliseconds` (90 s, `SEMIO_CONSENT_STALL_MS`) is asked once whether the consent is pending, never more often than every `checkCooldownMilliseconds` (60 s). Work means summed CPU growth of the child and its descendants of at least the script watchdog's `treeWorkMinimumMilliseconds` (the same threshold and the same `liveChildPidsV1` / `treeCpuMillisecondsV1` readers; an unreadable tree counts as work) or any output byte. A healthy answer keeps the child running and the next ask waits a cooldown, so a slow download is never harmed.
2. **Detection**: `probeStallConsentV1` runs two probes side by side. The existing reading probe `probeConsentV1` (lists, `EPERM` means denied) and the new `probeAccessBlockV1`, which asks the question that actually blocks (`[ -r root ] && [ -w root ]`, i.e. `access`) in a throwaway child with a 5 s timeout: no answer means `waiting`. This is needed because `stat`, `open` and listings keep answering during the pending dialog (section 10), so the reading probe alone cannot see it. The blocked child is SIGKILLed and unref'ed, never awaited. `tccd` inspection was not chosen: a timing-out call on the protected path is the direct observation and needs no private state.
3. **Refusal**: a `waiting` or `denied` verdict ends the tree (SIGTERM, then SIGKILL via the existing graceful termination) with the typed refusal code `consent` (exit status 4, retryable): `process.execution.consent-waiting` ("macOS is waiting for you to allow access to your Documents folder ... Click Allow, then run the command again" / German) or `process.execution.consent-denied`. A child that sits in uninterruptible `U` state cannot die, so `runOwnedCommand` stops waiting for its `close` after `abandonGraceMilliseconds` (3 s), destroys the streams and throws the refusal anyway.
4. **Preflight**: `runBoundedNativeDependencyToolV1`, the single runner of every native-dependencies child (cargo fetch/install/metadata, rustup, ...), now calls `requireNativeConsentV1` before spawning; a pending or denied consent refuses at once with the same typed refusal, a healthy answer is remembered 30 s per checkout so the commands of one step probe once. Checkouts outside Documents/Desktop/Downloads and other systems are `unprotected` and never touched (cross-platform no-op).
5. **Layering**: the process module owns only the injected `consentStall: {root, check, ...}` option of `runOwnedCommand`; the repo layer (`📦️dependencies/🔐️consent`) supplies the probe. The facade `📦️packages/🟦️typescript/🎛️execution` re-exports `consentStallRefusalV1`, `consentStallWindowV1`, `consentStallDueV1` and the types.

## Files (all below `🧰️framework/`)

- `🔨️modules/🏃️process/🎛️owned-execution/🔐️consent-stall/🧬️schema/🔣️.json` (new): policy, verdict and case schema.
- `🔨️modules/🏃️process/🎛️owned-execution/🔐️consent-stall/🟦️.ts` (new): rule, sampler, watcher, refusal.
- `🔨️modules/🏃️process/🎛️owned-execution/🟦️.ts`: option `consentStall`, output clock, watch start/stop, abandon race.
- `🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts`: facade re-exports.
- `🔨️modules/🏃️process/📖️texts/🔣️.json`: `execution.consent-waiting`, `execution.consent-denied` (en, de).
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔐️consent/🟨️.mjs` and `🟨️.d.mts`: `probeAccessBlockV1`, `probeStallConsentV1`.
- `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🔐️consent/🟦️.ts` (new): `requireNativeConsentV1`, `nativeConsentCheckV1`, `forgetNativeConsentV1`.
- `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🟦️.ts`: preflight and `consentStall` in `runBoundedNativeDependencyToolV1`.
- Tests (new): `🎛️owned-execution/🔐️consent-stall/🧪️tests/🟦️.ts` + `🔣️.json` (language-agnostic cases, validated against the schema with Ajv as third-party oracle), `🏗️build/🏡️resident/🧪️tests/🧱️access-block/🟦️.ts`, `📦️dependencies/🔐️consent/🧪️tests/🟦️.ts`.

## Test results (bun 1.4.2 from the repo cache, with `timeout`, fixtures in `os.tmpdir()`, probes injected, nothing below ~/Documents is probed for access)

- consent-stall suite: 12 pass, 0 fail (4 JSON cases, pure rule, window env, sampler, refusal texts en/de and exit 4, idle child ended with refusal, SIGTERM-ignoring child abandoned after grace, healthy consent left alone).
- access-block suite: 4 pass; resident consent suite: 17 pass; dependencies consent adapter: 5 pass.
- owned-execution + process texts suites: 18 pass, 0 fail.
- `⚡️caching/🧪️tests/📦️native-dependencies`: 1 pass, 8 fail with `wasm-bindgen 0.2.129 is required` and `caller-repository-root-refused`; neither mentions consent, they are environment failures of running the file outside the repo harness (no baseline run was possible without touching the shared tree).
- Not run: cargo compiles, `repo typecheck`, the live journeys job (untouched; its cargo children were not killed). The running job uses the sealed old code, so it needs the answer to the dialog or a re-run after promotion to benefit.

## Host action still needed

Answer the pending dialog "repo/bun would like to access files in your Documents folder" with Allow; afterwards the next run proceeds, and a future pending dialog ends in the typed refusal within about 90 s + one probe instead of hanging.

## Follow-up (coordinator)
- `⚡️caching/🚀️bootstrap/📦️dependencies/🧪️tests/held-batch.test.ts` failed with `ReferenceError: sameCallerCheckoutV1 is not defined`: the test transpiles `withPreparedNativeCargoBatchV1` in isolation and its injected bindings lacked the caller-checkout check another change added. Added the binding (asserts the original capabilities and `/fixture` root): 1 pass, 0 fail.
