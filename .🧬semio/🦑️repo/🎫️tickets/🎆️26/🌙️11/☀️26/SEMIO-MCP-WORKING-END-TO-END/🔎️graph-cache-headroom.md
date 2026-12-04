# 🔎️ Graph Cache Headroom Refusal

## Verdict

`repo run semio-hub-note-component:component:prototype` died with `Graph cache cannot admit original required publication headroom` although the host had 87 GiB free. The cause is a design gap, not a full policy maximum: the gate could only retire and then refuse, and the one place that grows elastic images (`graph.regrow` at command start) is a best-effort, non-waiting try that is silently skipped while any command holds the image.

## Live image (read-only inspection)

- `hdiutil info` and `df`: `/Users/ueli/Documents/semio/.cache/b/g/fixed.dmg`, mounted at `.cache/b/g/m` (`/dev/disk13s1`), 3.0 GiB filesystem, 2.0 GiB used, 980 MiB available (the error said 1027203072 bytes against 1073741824 required: 46.5 MB short). `image.json`: `filesystemBytes` 3220176896, `maximumPhysicalBytes` 3221225472 (the `elastic.graph.minimumBytes` / `floorBytes`).
- The backing file is sparse: 3220217856 bytes logical, about 2.07 GiB allocated on the host. Host disk: 87 GiB free.
- Configured maximum `elastic.graph.maximumBytes` is 32 GiB (the macOS return-blocks cap). The image is at 3 GiB, so it is not at its maximum and no policy raise is needed (unlike the native-storage ticket, where the Rust image already exceeded its maximum). Growth ceiling for this host: min(32 GiB, free + allocated - max(24 GiB, 5 %)) = 32 GiB.

## Root cause

1. `prepareBuildGraphOptionalHeadroomV1` (`🏗️build/📥️inputs/💾️storage/🟨️.mjs`) retires optional groups under exclusive maintenance, then throws when `availableBytes < requiredAvailableBytes`. It never asked whether the image could grow.
2. The only growth is `maintainTaskStoresV1` -> `regrowElasticImageIfQuiescentV1(... "graph")` at command start: one non-waiting exclusive try (`timeoutMs: 0`), `held` while any other command keeps the image attached, and every failure inside `growElasticImageInPlaceV1` collapses to `false`. With many agents running, the graph image is practically never quiescent, and the pressure threshold (`pressureFreeBytes` 1 GiB) equals the gate's requirement (1 GiB), so the image sits exactly in the band where nothing grows and the gate refuses.
3. The generic in-place grow with a required free amount (`minimumFreeBytes`) only existed for the Rust partition (hard-coded `partition !== "rust"`, rust policy), so no gate for graph or products could use it.

## Why `retiredBytes` was 0 with 274 MB retained optional

Not a bug in the accounting; the optional bytes are not group-retirable. `liveOptionalBytes` counts every leaf matching `OptionalPath` (278,364,160 bytes on the live image, matching 274,337,269 observed). `retireBuildGraphOptionalGroupsHeadroomV1` only retires whole groups `inference/(selections|contexts)/<hash>/<role>` for `role` in `np, ip, rr, mr, emoji-project-json.json.records, test-cases.json.records` (`Protocol.retirementRoles`). On the live image the retained optional bytes sit in the roles `oc` (about 259 MB, the `oc/xx.pack` leaves), `inference` (about 406 MB of mixed data) and `sa`, none of which is a retirement role; `np` is only 21 MB and `mr` is empty. So no group is eligible, `invalidateGroup` returns false and the loop ends with 0 retired, no `partial`, no `refusal`. Those leaves are evicted only by the ledger LRU on publication (`evictOptionalGraphLruV1`), not by the headroom gate. Even retiring all of them would not be the right remedy: the image holds 1.2 GB of `selected` and 37 MB of snapshots that are required, so a 3 GiB image is simply too small for a busy machine. I did not widen the retirement roles (their atomic proof protocol is closed and security-sensitive); the gate no longer depends on it.

## Fix

Every gate retires, then grows or waits, and refuses only when the host cannot provide the space.

- `📦️budget/📐️elastic/🚦️headroom/🟦️.ts` (new, one shared helper): `elasticHeadroomPlanV1(rule, facts)` is the one decision (admit, grow to a target, refuse). It grows by at least the missing bytes (or the rule's usual 1.5x step), bounded by host free bytes less the rule's reserve (`growHostFreeFloorBytes` / `growHostFreeFloorPercent`) and by the image maximum. `ElasticHeadroomRefusedErrorV1` renders bilingual refusals from the schema (`🧬️schema/🔣️.json`: `Messages`, reasons `host-free`, `image-maximum`, `host-unknown`, `image-unknown`, `grow-unsupported`, `held`); every text names the host free bytes and the image maximum. `ElasticHeadroomShortfallErrorV1` and `ELASTIC_HEADROOM_PROTOCOL_V1` (wait 120 s, 3 attempts) complete it.
- `📦️budget/🟦️.ts`: `repositoryPartitionHeadroomPlanV1(workspace, partition, availableBytes, requiredBytes)` feeds the plan from the receipt and the live host.
- `📥️opening/♻️reset/🟦️.ts`: the stretch tail of `growElasticImageInPlaceV1` is extracted (`stretchElasticImageV1`); new `growElasticImageToV1` waits (queued, bounded, cancellable) for the exclusive image lease instead of the non-waiting try, then grows in place. `📥️opening/♻️reset/📈️headroom/🟦️.ts`: `growElasticImageForHeadroomV1` plans, grows or throws the bilingual refusal.
- `🏗️build/📥️inputs/💾️storage/🟨️.mjs`: `prepareBuildGraphOptionalHeadroomV1` keeps its message but tags the shortfall (`code: "graph-headroom-shortfall"`, `headroom`). The graph writer's `maintain` loop catches only a real shortfall (available below required), closes the image, calls `growElasticImageForHeadroomV1`, and runs maintenance again (at most `maximumGrowAttempts`, then the original error). An optional quota overflow with enough free bytes is not grown.
- `🏗️compiler/📏️capacity/🟦️.ts` + schema: the compiler workspace gate already retires, relieves and waits (30 min); its refusal now also names the host free GiB and the image maximum in GiB (English and German).

### Audit of the other `statfs` gates

- Compiler workspace and nx put slots (`🏗️compiler/📏️capacity`, `🔌️nx`): retire, relieve, wait; growth happens one level up (native-storage ticket, `buildComponentClosureV1`). Only the message was incomplete (fixed).
- Optional quota, optional ledger and scoped-optional recovery (`🟨️.mjs` lines around `quota`, `📒️ledger/🟨️.mjs`): they refuse or skip optional publication, or require the tiny metadata peak. All run after `maintain` has ensured at least `minimumAvailableBytes` (1 GiB), so they are covered transitively and need no grow.
- Host-level reserves (`🧩️images` tree moves, `🔄️refresh`, `🚀️bootstrap` budgets, `🧰️tool-setup` disk preflight, remote-execution disk agents) measure the host volume, not an elastic image; there is nothing to grow, they already refuse only on host space.
- Limits: in-place growth exists on macOS only (as before). Elsewhere the gate refuses with `grow-unsupported`, naming host free bytes and the image maximum. The Rust gate keeps its own host reserve semantics (72 GiB, `storageGrowDecisionV1`); it is not rewired onto the elastic reserve.

## Tests

- `📦️budget/📐️elastic/🚦️headroom/🧪️tests/🟦️.ts` (5 pass): the language-agnostic fixture `🧫️fixtures/🔣️.json` (`liveGraph` = this run: needs 46,538,752 more bytes, host 87 GiB free, grows to 5 GiB less 1 MiB; `hostTight`, `imageMaximum`, `hostUnknown`, `admitted`, `minimumOnly`) is decided as written and as the independent Python model `🐍️oracle/🐍️.py` decides; a sweep never refuses while host and maximum allow growth; every refusal names host free bytes and image maximum in English and German; the partition wrapper reads receipt and host.
- `🏗️build/📥️inputs/💾️storage/🧪️tests/📈️headroom-growth/🟦️.ts` (6 pass): the real `withGraphFactWriterV1` with fixture `🧫️fixtures/🔣️.json` (`funded`, `shortfallThenGrown`, `hostCannotProvide`, `growthKeepsFalling`, `optionalQuotaExceeded`): the image is closed before the grow, maintenance is retried, the body runs once; and the gate tag of the real `prepareBuildGraphOptionalHeadroomV1`.
- Regression, all run with `repo test-file`: build-inputs-storage `🟦️.ts` (22), `💧️headroom`, `🤝️shared-writer`, `🚪️admission`, `🔒️lifetime`, `🪟️retirement-window` (its source-text assertion of the `maintain` loop updated), compiler capacity `🟦️.ts` (13) and `🤝️shared`, reset `🟦️.ts` and `🌱️regrow` all pass.
- Still failing, not caused by this change: `🎛️phase` (3 fail: `toolingUseScopesV1 is not defined`, from another agent's in-progress tooling change outside these files) and reset `⌛️wait` (the Rust reclaim wait skips with `backing-unavailable` in the test sandbox; it exercises the reclaim path, which this change does not touch).

## Not done

- No live `repo run` of the failing build (forbidden here) and no change to the live image: the next command that needs headroom grows it from 3 GiB to 5 GiB under the queued exclusive lease.
- Widening the group-retirement roles to `oc`/`inference`/`sa` is a separate design decision.
