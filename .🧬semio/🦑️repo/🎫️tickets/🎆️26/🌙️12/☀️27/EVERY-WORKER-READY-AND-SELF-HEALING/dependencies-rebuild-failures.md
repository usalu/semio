# Dependencies rebuild: failures of the 65-file stage run

Source: run 20261228T224617782Z-59614-ca26p0 (`repo stage test` of `~/.local/share/semio/dependencies-rebuild-after-change-stage`), exit 1.
"Only the fence" = the error block of that failure contains "Closed declared execution conditions required". "Other" = it does not. This says nothing about the cause of an "other" failure.
File paths are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/`.

Totals: 287 pass, 84 fail; 21 failing files.

| File | Fail (bun count) | (fail) lines | Fence | Other |
|---|---|---|---|---|
| `💾️storage/🧪️tests/🏭️producer/♻️recovery/🟦️.ts` | 2 | 2 | 2 | 0 |
| `💾️storage/🧪️tests/🏭️producer/❔️diagnostic/🟦️.ts` | 2 | 2 | 0 | 2 |
| `💾️storage/🧪️tests/🏭️producer/🏺️retained/🟦️.ts` | 2 | 2 | 2 | 0 |
| `💾️storage/🧪️tests/🏭️producer/💥️publication/🟦️.ts` | 2 | 2 | 2 | 0 |
| `💾️storage/🧪️tests/🏭️producer/📋️ready/🟦️.ts` | 2 | 2 | 0 | 2 |
| `💾️storage/🧪️tests/🏭️producer/📦️complete/🟦️.ts` | 2 | 2 | 2 | 0 |
| `💾️storage/🧪️tests/🏭️producer/🔁️reuse/🟦️.ts` | 2 | 2 | 2 | 0 |
| `💾️storage/🧪️tests/🏭️producer/🔗️missing/🟦️.ts` | 2 | 2 | 2 | 0 |
| `💾️storage/🧪️tests/🏭️producer/🔗️subset/🟦️.ts` | 2 | 2 | 2 | 0 |
| `💾️storage/🧪️tests/🏭️producer/🧊️diagnostic/🟦️.ts` | 2 | 2 | 0 | 2 |
| `💾️storage/🧪️tests/👓️reading/🟦️.ts` | 44 | 44 | 41 | 3 |
| `💾️storage/🧪️tests/📈️profile/🟦️.ts` | 1 | 1 | 0 | 1 |
| `💾️storage/🧪️tests/🔗️pair/retry-diagnostic.test.ts` | 1 | 1 | 0 | 1 |
| `💾️storage/🧪️tests/🔗️pair/🟦️.ts` | 1 | 1 | 0 | 1 |
| `💾️storage/🧪️tests/🔭️providers/pressure.test.ts` | 5 | 5 | 5 | 0 |
| `💾️storage/🧪️tests/🔭️providers/shared-read.test.ts` | 3 | 3 | 3 | 0 |
| `💾️storage/🧪️tests/🔭️providers/🟦️.ts` | 4 | 4 | 4 | 0 |
| `💾️storage/🧪️tests/🕳️absent-generation/absent-generation.test.ts` | 2 | 2 | 0 | 2 |
| `💾️storage/🧪️tests/🚧️fence/🟦️.ts` | 1 | 1 | 0 | 1 |
| `💾️storage/🧪️tests/🚰️deferred-flush/stage-flush.test.ts` | 1 | 1 | 0 | 1 |
| `💾️storage/🧹️retirement/📄️generation/🧪️tests/🟦️.ts` | 1 | 1 | 0 | 1 |

## First error line of every "other" failure

### `💾️storage/🧪️tests/🏭️producer/❔️diagnostic/🟦️.ts`

- neutral dependency Source owner Store command diagnostic-undefined: `error: expect(received).toBe(expected) | Expected: true | Received: false`
- (unnamed): `error: expect(received).toBe(expected) | Expected: true | Received: false`

### `💾️storage/🧪️tests/🏭️producer/📋️ready/🟦️.ts`

- neutral dependency Source owner Store command ready-second: `error: expect(received).toBe(expected) | Expected: true | Received: false`
- (unnamed): `error: expect(received).toBe(expected) | Expected: true | Received: false`

### `💾️storage/🧪️tests/🏭️producer/🧊️diagnostic/🟦️.ts`

- neutral dependency Source owner Store command diagnostic-frozen: `error: expect(received).toBe(expected) | Expected: true | Received: false`
- (unnamed): `error: expect(received).toBe(expected) | Expected: true | Received: false`

### `💾️storage/🧪️tests/👓️reading/🟦️.ts`

- portable capture observes and rechecks only declared bindings under the shared owner: `no error line in the log before this (fail)`
- binding endpoint observation scans each completed leaf only once more before returning: `error: expect(received).toBe(expected) | Expected: true | Received: false`
- neutral borrowed provider normalization publishes only its Native alias then strict verification succeeds: `error: expect(received).toThrow(expected) | Expected substring: "candidate metadata capacity" | Received message: "requireClosedDeclaredExecutionConditionsV1 is not defined"`

### `💾️storage/🧪️tests/📈️profile/🟦️.ts`

- every Windows native symbol of the relative layer is counted and the producer prints the profile line: `error: expect(received).toContain(expected) | Expected to contain: "purpose:\"binding-profile\"" | Received: ""`

### `💾️storage/🧪️tests/🔗️pair/retry-diagnostic.test.ts`

- the real retry owner reports each bounded typed refusal without altering the retry: `error: Binding retry owner missing`

### `💾️storage/🧪️tests/🔗️pair/🟦️.ts`

- binding recapture admits one pre-effect descriptor refusal only: `error: Binding retry owner missing`

### `💾️storage/🧪️tests/🕳️absent-generation/absent-generation.test.ts`

- the declared provider walk names the generation it refuses, a missing generation included, and nothing else: `error: a generation that was never built`
- (unnamed): `error: a generation that was never built`

### `💾️storage/🧪️tests/🚧️fence/🟦️.ts`

- dependency producer keeps the full fence at every interval and after the final verification: `error: expect(received).toBeLessThan(expected) | Expected: < -1 | Received: 310`

### `💾️storage/🧪️tests/🚰️deferred-flush/stage-flush.test.ts`

- fresh input staging retains native file and parent durability without duplicate flushes: `error: expect(received).toBe(expected) | Expected: 15 | Received: 17`

### `💾️storage/🧹️retirement/📄️generation/🧪️tests/🟦️.ts`

- private selected reference owner holds roster pins and refuses incomplete proofs before its body: `error: valid: Error: ENOENT: no such file or directory, lstat '/store'`

## Not verified

- `💾️storage/🧪️tests/🏭️producer/🟦️.ts`: "Not a test file", a declared helper (child program) of the caching suite table
- `🧾️incremental/🧪️tests/🟦️.ts`: its declared needs are unmet on this machine: condition tracked-checkout

## Text anchors of source-law tests, counted in the live 💾️storage/🟦️.ts

- 🚧️fence/🟦️.ts needs `for(const scope of requested)`: 0 occurrences in live.
- 📈️profile/🟦️.ts needs `mark=>publishJavascriptDependencyPreservingSourceDescriptorV1(binding`: 0 occurrences in live.
- 🔗️pair/retry-diagnostic.test.ts and 🔗️pair/🟦️.ts needs `retryJavascriptDependencyBindingV1`: 0 occurrences in live.

## Live comparison, part 1 (29 December, about 06:53)

Run 20261229T055324424Z-23022-e0doob, `repo test-file` on the live tree, offload never, exit 1. All 7 files fail on live with the same fail counts and the same first error lines as in the stage run.

| File | Live fail / pass | Stage fail |
|---|---|---|
| `📈️profile` | 1 / 2 | 1 |
| `🔗️pair/retry-diagnostic.test.ts` | 1 / 0 | 1 |
| `🔗️pair/🟦️.ts` | 1 / 3 | 1 |
| `🕳️absent-generation` | 2 / 0 | 2 |
| `🚧️fence` | 1 / 9 | 1 |
| `🚰️deferred-flush/stage-flush.test.ts` | 1 / 0 | 1 |
| `🧹️retirement/📄️generation` | 1 / 5 | 1 |

Part 2 (entry 63013, about 06:57, exit 1): producer `❔️`, `📋️`, `🧊️` each 2 fail / 2 pass and `👓️reading` 44 fail / 45 pass, the same counts as in the stage run. All 11 files with an "other" failure also fail on live.
