# Graph retirement intents: remount-stable identities

## Incident
2026-12-14 18:05, every repo graph-service start failed with "Bound retired graph namespace changed". The retirement intent persisted `plan.identity` as `dev:ino:mode`. The graph APFS image was remounted and got a new device number, so the identity never matched again and the resident service was bricked until the intent pair was deleted by hand.

## Fix (closures/🟦️.ts, closures/🧬️schema/🔣️.json)
- Persisted directory identity is now `ino:mode` (`directoryIdentity`). Persisted member stamp is `ino:mode:nlink:size:mtimeNs:ctimeNs` (`durableStamp`), compared with `durableDriftV1` (same / touched / moved). In-memory stamps and ancestor checks keep `dev`.
- The intent file lives inside the image, so it is bound to that image without an extra UUID.
- Schema: `RetirementPlan.identity` and `directories[].identity` match `^[0-9]+:[0-9]+$`; `members[].stamp` matches `^[0-9]+(:[0-9]+){5}$`. Old intents are not migrated: they fail the schema.
- `RetirementIntentRefusalV1` (code `GRAPH_RETIREMENT_INTENT_REFUSED`, fields `intent`, `reason`) replaces the untyped Errors for every intent-bound refusal in `retirementCatalog`, plus unparsable JSON.
- Resident: `retirementIntentOfV1` classifies it; refusal `host-graph-retirement-intent` (en/de, retry never) names the intent file and says to remove the pair.

## Audit
Other uses of dev in the graph headroom code (`selectedDirectoryIdentityV1`, digest `image.dev`, proof `stamp`, `ancestor`) are in-memory within one call. The member index stamp already omits dev (`memberStampV1`).

## Tests
New `closures/🧪️tests/🔁️remount-identity` (3 tests pass): stamp and identity vectors with a simulated remount (same ino, different dev) checked against a SQLite oracle; Ajv and the repo validator refuse device-bearing identities; `retirementCatalog` passes after a remount and throws the typed refusal for legacy, replaced and edited intents, which the resident classifier recognises. `📇️formats` fixtures were updated to the new shapes.

## Leftovers
- No doctor probe or repair exists for stale retirement intents (it would be Rust, cargo not run). The refusal says to remove the pair and run `repo doctor` to inspect.
- `📇️formats/🟦️.ts` still has 3 failures that are not from this change: the `receipt` kind is accepted by the schema while the fixture says refused, and two tests hit `sameClosureReadDescriptorV1` / `refuseCachingV1` not defined in extracted code.
- `♻️groups/🟦️.ts` fails 15 of 16 in this environment ("Native storage child must be the sibling o-<hash>"), so the end-to-end retirement flow is not verified there.
- Nx graph `NxGraphCurrentMaintenanceStampV1` carries `dev` (nx/graph/🟦️.ts) and was not audited.

## Follow-up 2026-12-14 (neighbour suites, stamp audit, doctor repair)

### 1. Attribution and fixes of the neighbouring failures
None of them came from the remount change or from other agents' uncommitted work; they predate it (HEAD `2dab52f8517`, Dec 9) and were fixed in the test harness or the fixture provider.

`📇️formats/🟦️.ts` (3 failures, now 4 of 4 pass). The suite extracts declarations from the sources with the TypeScript compiler and runs them with hand-made ports.
- `sameClosureReadDescriptorV1` not defined: the read worker (`👷️closure-read-worker/🟨️.mjs:28`, committed) calls it from `bytesAt`; the extraction list lacked it and its ports (`stampFields`, `settleDescriptorV1`, `descriptorFactsOfStampV1`, `descriptorFactsV1`, `isConcurrentEditV1`). Added the declaration to both extraction lists, imported the real descriptor and churn functions, passed `stampFields`.
- `refuseCachingV1` not defined: `🏷️names/🟦️.ts:9` (`role`) throws a typed refusal; the test now passes the real `refuseCachingV1`. The second snapshot test also needed `IncompleteClosureRefusalV1` (class, not extractable) for the extracted link guard.
- `receipt` accepted although the fixture says refused: the schema enum of `RetirementPlan.members[].kind` (committed Dec 9) already holds `member-index publication receipt analysis progress`; the fixture `memberAdmission` was stale. `receipt` and `publication` are now accepted, `analysis` and `progress` added (15 rows, fixture schema bounds 15), the SQLite oracle list extended.

`♻️groups/🟦️.ts` (15 of 16 failed, now 16 of 16 pass, about 175 s):
- "Native storage child must be the sibling o-<hash>": `withRepositoryCacheGraphFixtureV1` (`📥️opening/🏪️store/🟦️.ts`, unmodified at HEAD) still placed the diagnostics child at `<parent root>/tmp/gf-<hex>`, which the sibling law (`requireNativeStorageChildPathV1`, `💾️storage/🌐️platform/📋️contract/🟦️.ts:57`) refuses since Dec 9; the sibling fixture `withRepositoryCacheStoreFixtureV1` was migrated, this one was not. It now uses `nativeStorageSiblingDirectoryV1(nativeStorageSiblingParentDirectoryV1(parent.root), hex40)`.
- Behind it, 8 tests expected the untyped intent messages; the remount change made them `GRAPH_RETIREMENT_INTENT_REFUSED` ("Graph retirement intent refused: <reason> (<path>)"). Regexes updated (manifest-changed, member-changed, ancestor-changed, new-member, travelled-spill foreign-member).
- Behind that, 3 `member-*` scenarios exceeded the 256 character path law, because the sibling root `o-<40 hex>/m` is longer than the old nested one (leaf was 260). The test now uses `contexts` instead of `selections`, the pack stem `0-0-<16 hex>.pack` and the records directory `1.json.records` (leaf 237).
End to end retirement (prepare, rename, commit, settle, ancestry, foreign member, cancellation) is verified again by this suite.

### 2. Persisted st_dev audit
- `NxGraphCurrentMaintenanceStampV1` (`🔌️nx/📦️graph/🟦️.ts:339`) is not persisted: it is observation DATA gathered and compared inside one maintenance command under custody (`rootStamp` against `current.dev` of the same request); nothing writes it into an image. No change.
- Retirement intents, member index (`🗂️members`, `memberStampV1`), headroom leaf/directory stamps: remount-stable or in memory (previous section).
- `directory-stamps.json` (`🏗️build/🕸️graph/🕰️generations/🗂️directory-stamps/🟨️.mjs`, persisted in the graph image) keeps `[mtimeMs, ino, dev, links]` of observed workspace directories. Those directories are not in a remountable image; a changed device only costs one precise re-check (the table is advisory: "losing the write only costs the next pass a precise check"). Left as is: dropping `dev` would weaken the unchanged-directory shortcut.
- Native storage allocation `backing` (`dev`, `ino`, size) in the parent journal names the image file on the host volume, compared against the live backing: owner is native storage (other agents' uncommitted work in `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage`), not touched.

### 3. Doctor finding and repair for refused retirement intents
- Rule `storage.graph-retirement-refused` (error, owner storage; data `partition intent reason directory`), repair `storage-retirements` (area storage), command `repo doctor --fix --only=storage`.
- Facts: partition gets `retirement` (`ok|refused|none`), `retirementIntent` (64 hex), `retirementReason` (`closed-intent|bound-namespace`); schema, TS type, fixture case 73, oracle entry, mutation tests.
- Probe `🔎️probes/💾️storage/🕸️retirement/🦀️.rs`: validates each `retired/<64 hex>.json` of the graph image against the authored `RetirementIntent` definition of the closure schema (`OwnedJsonSchemaValidator`, same document Ajv checks) and, for an existing `<id>.d`, compares its inode:mode with `plan.identity` (`bound-namespace`). Repair: exclusive image lease tried once, no live native storage holder (`journal::storage_held`, now public), then for every refused and committed intent removes the `.d` data first and the intent last; uncommitted intents, accepted intents and a group in its original place stay; dry run, progress and cancellation honoured. Custody here is the doctor's exclusive image lease plus the holder check (the TypeScript maintenance custody has no Rust twin).
- Resident message `host-graph-retirement-intent` (en/de, `🏡️resident/🧬️schema/🔣️.json`) now says to run `repo doctor --fix --only=storage` instead of removing the pair by hand.
- Vectors `🕸️retirement/🧪️tests/🔣️.json` (10 intents) are read by Ajv and the repository validator (TS) and by the Rust tests.

### Results (mcp__repo__test_file)
- `📇️formats/🟦️.ts`: 4 pass, 0 fail. `♻️groups/🟦️.ts`: 16 pass, 0 fail. `🔁️remount-identity/🟦️.ts`: 3 pass. Doctor `🧪️tests/🟦️.ts`: 10 pass. Doctor retirement vectors: 2 pass. Doctor journal vectors: 2 pass.
- Rust (probe, analysis, tests, oracle, fixture) was NOT compiled: a GIS component run (`repo run semio-hub-gis-component:component:prototype`, pid 60228) was active, so no cargo ran. To verify: `cargo test -p semio-framework-repo-cli` filtered to `retirement`, `storage_tests` and the doctor `oracle` test (`semio-framework-repo-doctor`, the oracle compares the new case 73).

### Leftovers
- Run the Rust tests above once cargo is free.
- Uncommitted refused intents are reported and left (the repair never guesses); a plan hash mismatch of `<id>.json` is not a doctor verdict (only schema and bound directory are).
- `directory-stamps.json` and native storage `backing.dev` as in section 2.
