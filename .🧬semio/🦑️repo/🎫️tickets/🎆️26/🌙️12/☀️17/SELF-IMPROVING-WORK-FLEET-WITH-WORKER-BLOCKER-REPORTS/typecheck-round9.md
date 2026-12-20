# Typecheck of rounds 7 to 9

Command: `SEMIO_LANGUAGE=en repo typecheck --json --local --no-importers -- <files>`, in batches (a single call with all 360 files is refused as too large for its publication bound). Pinned bun 1.4.2 for the tests.

## The 12 listed files

First run (12 files, 15 diagnostics, 8 distinct) and what each needed:

| File | Diagnostic | Fix |
| --- | --- | --- |
| `🔌️client/🟦️.ts` 85 | `RetainedSourceRequest` not a `Definition` | added to the `Definition` union of `📐️policy/🟦️.ts` (the schema already defines it) |
| `🔌️client/🟦️.ts` 143-145 | `headroomMegabytes` on the union `{origin}` | `ready` is typed `readonly RemoteCandidateV1[]`; the target's need is read once (`need`) because `target` is a `let` lost inside the callback |
| `🩺️why-not-ready/🟦️.ts` 157 | TS1294 parameter property | explicit field and assignment in `FleetObservationError` |
| `🔁️replica/🟦️.ts` 2398 | `bigint` stat | `let info:Stats\|undefined` |
| `🔁️replica/🟦️.ts` 2652 | `string\|undefined` to `string\|null` | `head.sha256??null` for `ringOf` |
| `🔁️replica/🟦️.ts` 3205 | event `echo-refused` unknown | added to the `event` enum of `🧬️schema/🔣️.json` and to `ReplicaEventV1` |
| `🔁️replica/🟦️.ts` 3665 | `startedMs` missing | `replica.startedMs` passed to `escalateExhaustedV1` |
| `🛟️supervisor/🟦️.ts` 578 | mode `adopt-store` not in `DirectiveV1` | `mode?:"restart"\|"rebaseline"\|"adopt-store"` (the schema and the validator already allow it) |

The other seven files had no diagnostic. A later run over the 12 plus 33 further files showed only a transient import conflict in `🚦️ready/🟦️.ts` caused by a concurrent edit (it was resolved by the concurrent editor with an import alias).

## Further files of rounds 7 to 9

Two batches (`files` 120 each) found the diagnostics below. Fixed at the type level, no `any`, no `@ts-ignore`:

- `🧪️tests` of why-not-ready, tiers, journal, status, lost-layout, live-cut, heads, bound-policies, census, mesh lost, cache-health, maintenance, operation-ride, lock-hold: fixture values from JSON were widened to `string`/`number`; the comparison is now `expect<unknown>(...)` or `expect<string>(...)`, `Object.assign` for the `fetch` double with `preconnect`, `roleOf():"submit"`.
- Test fixtures: `evidence` with `as const` literals (process matrix), `row:GreenReceiptBodyV1` (ready), `ReadyLocalStateV1` for the shared state (degraded loop), typed `connect` and `write` parameters (resident start), `const never:readonly string[]` (first-ready), the removed `nextAttemptMs` property (resource-retry), `lock.test` `status:number|null`.
- Sources: `👷️agent` `roles:Readonly<Record<string,number>>`, `📦️budget/📥️opening/🏪️store` missing partition refused as invalid request, `🧺️lost` and `🔌️client` details, `🌱️birth` `rootDevPlaygroundFreshCapabilitiesV1` returns `NativeBuildCallerCapabilitiesV1|null`, `⌨️command` the cancelled local run carries `truncated:false`, `🦀️cargo-closure` and `🔌️keep-alive` parameter properties (TS1294), `🩺️preflight` refusal lookup without cast, `🏗️checkout-snapshot` `lstatSync` for `throwIfNoEntry`, `📖️texts` two missing keys `pruning.deferred-foreign-descriptors` and `pruning.foreign-descriptors-hold-store` (en and de), `🛰️fleet/🧬️schema` limit `maximumMetadataBytes` (read by `⚙️core.ts`), plugin `driver-stages` call without the unknown `write` option, `🚑️healer/🟨️.d.mts` declarations aligned with the script (`healEnrolledV1` row, `healDirectModeV1` third argument and `adopt-store`, `healAuditFileV1`, `healRebaselineOffendersV1`, `healHeldReleaseOnceV1`).

## Not fixed (owned elsewhere or in flight, listed with the reason)

- `🛰️remote-operation/📐️policy/🟦️.ts` and `📦️artifacts/🟦️.ts`, `⌨️command` 200, `🧪️tests/📦️artifacts`, `🧪️tests/📏️measured`: a concurrent edit reads `unboundNativeOperations` and passes a third argument to `remoteRunArgumentsV1`; the schema key is not authored yet. The tests that load the policy (`🧪️tests/🟦️.ts`, `cache-health`, process matrix) fail at runtime for the same reason until that lands.
- `🏃️process/…/🍎️image/♻️reclaim/🟦️.ts` (13): the Linux and Windows reclaim contracts were removed from the schema in commit 773 (`934560b5ec9`), the code still reads `protocol.linux` and `protocol.windows`. Decision needed: author the contracts again or delete the two ports.
- `native-build` `childSuperseded` (storage and cleanup command), `🔁️detach` test, `⌨️command/📥️entry/🤝️runtime-exec` (`boundDependencies` replaced by `bindingProjection`, already noted in `door-leftovers-round6.md`), `🧹️pruning` none left, `🧱️walk-farm` test (`ownerWalkFarmBindingV1` does not exist in the `.mjs`), `🧹️gc` test (expects an unimplemented `sleep` backoff and `NativeImageFullErrorV1`).
- `🚑️healer/🩹️held-release` and `↩️restore` `.mjs` have no declaration files (TS7016 and implicit `any` in `🧪️tests/↩️restore.ts`), `🧹️disk-sweep` likewise, `🪞️heads` result type lacks `requested` and `reasons`, `🕸️mesh/🧪️tests/🖼️placed-images` imports `meshPlacedImagesV1` which the script does not export, `🔭️census` test casts `meshCollectV1` to a shape it no longer returns, `🚨️emergency` and `🩺️attest` test fixtures disagree with the current types (`faults`, `fd`).
- `🚢️fleet-status/🩺️why-not-ready/🟦️.ts` 130: appeared after a concurrent edit (`kept`, fallback) after the first runs passed; the callback is now annotated `:FleetBlockerV1` so the next run names the exact property.

## Bun tests (pinned bun, by explicit path, 98 files of the touched modules)

93 of 98 passed at the first run. Fixed: scheduler test harness pins `busyLeaseFactor:1` (another ticket introduced a default factor that made `advance(11)` no longer lose the worker; 40 pass), remote operation catalogue test lists `dev process-matrix` (39 pass).
Still red and not caused by these rounds: `🧾️incremental/🧪️tests/🔗️retained` (asserts a `scoped-read` call text the producer never had at HEAD), `🚨️emergency` (5, test of another ticket), `🧬️daemon.ts` (a helper process, not a test), and the policy-dependent ones above. After the later edits the `heal.test.ts` of the reservation store fails because `repositoryCacheChargeVerdictV1` was removed from `🎟️reservation/🟦️.ts` by a concurrent edit (06:17).

## Final result

Last full run over 105 files (all files fixed here plus the further files of rounds 7 to 9): 38 errors, none in the files named in the first diagnostics list apart from the ones that belong to the concurrent edits above.
Last targeted run (6 files: why-not-ready, preflight, dependency storage, census test, replica, client; `repo typecheck --local --no-importers`): 8 errors. Replica, why-not-ready, preflight and the dependency storage had none. The client's 5 errors and the census test's 2 are all outside these rounds: the policy file `📐️policy/🟦️.ts` lost `RemoteRetainedSourceRequestV1`, `RemoteArtifactV1` and `artifacts` between 06:46 and 07:15 (every lane copy of that time already lacks them while `📦️artifacts/🟦️.ts` and the worker import them), the census test casts `meshCollectV1` to a shape it no longer has.
The checks ran with a capacity wait of up to 25 minutes each; four runs were cancelled from outside with SIGTERM while waiting for the graph service and had to be repeated.

Concurrent writers overwrote some of the fixes during the session (`📐️policy` `Definition`, `⌨️command` `truncated:false`, `🩺️preflight`); they were applied again after re-reading. Re-check these three after the owner of the policy refactor finished.
