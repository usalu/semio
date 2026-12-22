# Why fleet workers do not serve about half of the time (2026-12-22)

Read-only investigation from g1-server. Labels: **[code]** verified in source, **[measured]** observed, **[inferred]** conclusion not directly observed.

Paths are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/`. Short names:
`worker` = `🌐️remote-execution/🚀️offload/🔬️checkout-test/👷️worker/🟦️.ts`, `serves` = `.../🔬️checkout-test/🍽️serves/🟦️.ts`, `replica` = `.../🔬️checkout-test/🧭️replica/🟦️.ts`, `placement` = `🌐️remote-execution/🗓️scheduler/⚖️placement/🟦️.ts`.

## Summary

- **Root cause [code]:** "is my sealed implementation current?" is keyed on the replica cursors of **every** origin, not on the implementation's sources. Any journaled write anywhere (a ticket note, a blocker line) makes the worker "promoting" and runs a full verified promotion of all entries, even though nothing it seals changed.
- **[measured]** 13:59-14:19: 1 of 51 journaled changes touched the implementation closure. The hub ran 19 verified promotions; all 19 ended `nothing-staged`.
- **The loss is real placement loss**, not only a reporting artefact, but it costs throughput only while actions are queued.
- **Fix:** before promoting, prove the sealed snapshot against the live closure (the same predicate promotion itself uses for "fresh"); never queue promotions for obsolete cuts; republish when a promotion ends.

## 3. Real cost of `serving:false`

- **[code]** The same verdict object drives the record and the placement. `refreshProperties` sets `standing` and publishes it (worker:136); `properties` then adds `semio-serving=recovery` (worker:135), and the changed properties are re-registered every refresh tick (`👷️worker/🟦️.ts:741-742` of remote-execution, 15 000 ms).
- **[code]** The scheduler then **skips** that worker for every action whose platform has no recovery capability (`tools`, `doctor`): placement:124-127 and 130-133. Nothing is refused; the action goes elsewhere or stays queued. After `unmatchedSeconds` with no candidate at all it is reported `unmatched` (`🗓️scheduler/🟦️.ts:639-640`).
- **[code]** Affected: test files, typecheck, cargo, graph, run and all other remote operations, **and rustc compile actions**, which do not use the checkout or this gate at all (the filter is not limited to checkout work).
- **[code]** A job that still reaches `begin` waits for the promotion (`wait=true`, worker:67-68, 142) and is refused `not-ready` only if the verdict after the wait is still not serving (worker:143). Recovery operations never wait.
- **[code]** Direct peer selection ignores `serving.json`: rows carry it (`🛰️sidecar/🚦️ready/🩺️workers/🟦️.ts:139`), eligibility receives only liveness, platform and refusal (replica:153). A job pinned to a non-serving peer therefore sits queued **[inferred]**.
- **Does the measurement overstate the loss?** The record is written only at refresh ticks, and the verdict is taken at the instant a promotion **starts**, so a 6 s promotion shows as at least 15 s of "not serving". But the placement property is held for exactly the same time, so the exclusion is real. It is lost **capacity** only while there is queued work; queue depth during pauses was **not measured**. Conversely, the promotions themselves are a second, unreported cost (below).

## 5. Smallest correct fix

### Recommended: F1 + F2 + F3 (one change in the implementation port)

**F1. Prove before promoting.** In `promoteImplementationV1` (worker:208-230): when `settled !== cut`, first ask whether every entry (door and each kernel) has a current pointer whose receipt passes `sealedExactSourceV1(root, receipt, policy, env)` (`🏛️sealed/🟦️.ts:332-334`, drift walk :310). If yes, set `settled=cut` and answer `sealed` without spawning. Only otherwise promote.
- Correctness: this is the predicate under which `promote` itself answers `fresh` (`🏛️sealed/📤️promotion/🟦️.ts:543`), so the gate proves exactly what it proves today. The snapshot covers file hashes, directory listings, absent paths and stamped lock/`package.json` files. A change in the closure still promotes. Test inputs are unaffected: jobs run in the live checkout (worker:120, `cwd:input.root`) today too, and the cut never pinned it. Require all entries fresh, so door and kernels cannot be a mixed set. A blocked tree stays `failed`.
- Must not block the agent loop: the walk is 5 210 sealed files (7 614 paths with absences) plus 1 311 listings; a Python stat walk took **600-750 ms [measured, load 62]**. Run it in a worker thread or child process, single-flight (related: the known synchronous native-input walk, blocker g1-server-1257).
- Files: `worker` (port), a new exported "is the sealed implementation live" function in `🏛️sealed/` over `sealedEntryOfV1`, `readSealedPointerV1`, `readSealedReceiptV1`, `sealedExactSourceV1`; `serves/🧬️schema/🔣️.json` (description of `Implementation`, schema first).

**F2. Never queue obsolete cuts.** worker:213 does `flight.done.then(()=>promote(cut))` for each different cut, so N cuts seen during one flight cost N further full promotions, and while they run `observe(current)` is `undefined`. Keep one "latest requested cut"; a non-waiting judge must not queue at all; a waiting job waits for the flight that covers the latest cut.

**F3. Republish when the flight ends.** Trigger the property refresh from the flight's completion instead of waiting up to 15 s (worker:136, 200; remote-execution `👷️worker/🟦️.ts:740-742`). Report the running flight's `sinceMs` while another cut's flight runs, instead of the "0 s" fallback (worker:70, 227).

**Tests and vectors pinning today's behaviour**
- `.../🔬️checkout-test/🧪️tests/🟦️.ts`: 917-933 (promotes "once per cut before it runs anything"), 934-944 (promoting, then sealed), 945-955 (`previous`), 956-973 (recovery property and published sequence), 974-993 (real port: success remembered "per cut only", same cut not promoted twice).
- `serves/🧪️vectors.json` (20 verdicts, 3 retry rows), `serves/🧪️tests/🟦️.ts`, `serves/🐍️.py`: the pure verdict does not change.
- `🛰️sidecar/🚦️ready/🍽️serving/🧪️tests/` and `🧪️vectors.json`: record format unchanged.
- To add (test first): a language-agnostic decision table (cut moved x closure fresh x flight x failed -> spawn / sealed / wait) with the Python model as second implementation; real-port cases "cut moved, closure fresh, no spawn", "one closure file changed, one spawn", "three cuts during a flight, at most one follow-up".

**Expected gain [inferred from measured]:** in 13:59-14:19 a promotion would have been due once (14:18:08) instead of about once per refresh tick with a change. At 20-75 s per promotion the serving share would be about 94-98 % instead of 23-65 %, and the hub would have run 1 verified promotion instead of 19. This assumes m11's continuous pause (below) is the queue; if it is not, m11 needs its own fix.

### Additional: F4. Do not withhold rustc actions

`placementServesV1` (placement:124-127) should withhold only work that runs on the checkout (checkout test files and remote operations), not rustc actions, whose inputs come from content storage. Risk: confirm that no rustc action depends on the sealed tool of the worker before changing it. Tests: `🗓️scheduler/⚖️placement/🗣️standing/🧪️tests/🟦️.ts:50, 62, 98` and its `🐍️.py`. Gain: rustc capacity during the remaining pauses; volume not measured.

### Alternatives considered

| Alternative | Verdict | Risk / gain |
|---|---|---|
| Settle time before a new cut | reject | Serves a stale tool for the settle period when the closure did change; does not stop promotions for unrelated writes under steady traffic. |
| Cut only over the implementation's source closure | equivalent to F1, worse form | Filtering journal paths needs the closure list and misses unjournaled or lagging writes; F1 reads the actual bytes. |
| Keep serving the last sealed state while promoting (`previous` port, per command) | later, not the smallest | Safe only if every entry a job needs is digest-equal in both states, which is unknown until the new state exists; needs the content-addressed state and environment pinning. F1 covers the dominant case. |
| Serve the old snapshot for any job while promoting | reject | A job could run an older tool against a newer tree. |
| Longer refresh interval | reject | Hides the signal and lengthens exclusions. |

## 1. What defines the cut; why `previous` never appears

- **[code]** The cut is `replica.cut()` = the applied cursors `{origin: {segment, bytes}}` of all origins (`🤝️shared-worktree/🔁️replica/✂️live-cut/🟦️.ts:9-10`, read at replica:72, 158), stringified at worker:66. Every applied journal line changes it: any file, any folder, any origin. A replica record older than 30 s yields no cut (`"none"`).
- **[code]** `settled` holds one cut string (worker:210); `observe` answers `sealed` only for exactly that string (worker:227).
- **[code]** `previous.serves` would be `ownSourcesUnaffectedV1` (`🏛️sealed/🌳️state/🟦️.ts`): every needed entry has the same manifest digest in both states. **It is never computed in production**: `createCheckoutTestsV1` is built without a `previous` port (worker:200), so `previous` is always `undefined` (worker:66, 70). The verdict order (serves:45-47) can therefore only yield `sealed`, `promoting` or `promotion-failed`. The doc comment at worker:39 says the port is "offered by the content-addressed sealed state ... until then no worker passes it".

## 2. What a promotion does and how long it takes

- **[code]** It spawns `repo test-file` with `SEMIO_REPO_SEAL=promote`, 300 s limit (worker:217). That is a **verified** promotion: under host capacity admission it stages the door and every kernel, then commits or rolls back (`🏛️sealed/🚦️trampoline/🟦️.ts` `mode==="promote"`; `🏛️sealed/✅️verification/🏃️promote/🟦️.ts`). With nothing changed it still walks every entry and records `nothing-staged`.
- **[measured]** Hub, 14:21:58-14:27:19 (process list sampled every second): 4 promotions, about 6, 14, 21 and 24 s of process age at last sighting (lower bounds); node child 400-480 MB RSS; a promotion was running about 20 % of the time.
- **[measured]** Hub `verifications.jsonl`, 13:59-14:19: commit came 4-52 s (median about 24 s) after the preceding journal event (includes up to 15 s detection).
- **[measured]** g1-m15 showed one flight reaching 73 s.
- **Why "for 0 s" [code]:** two paths. (a) A new flight is created in the very tick that judges it (`sinceMs=now`, worker:222). (b) A flight for **another** cut is running, so `observe` returns `undefined` and worker:70 substitutes `{state:"promoting",sinceMs:now()}`. `sinceMs` is per flight; an unobserved cut always reads 0.
- **[measured]** g1-m11 published `promoting 0 s` at every tick from 14:22:36 until at least 14:29:21, while its attested cursors did not change over a 90 s sample and the fleet journaled only 6 events in 14:21:58-14:27:19. So it was not following new writes. **[inferred]** A backlog of queued obsolete cuts (F2) is the leading explanation; its own replica cut record or process list was not readable from here, so it is unproven. Check on m11 before assuming F2 fixes it.

Sampled serving share by time, 14:21:58-14:27:19 **[measured]**: server 77 %, m02 66 %, m07 73 %, m11 0 %, m13 72 %, m15 18 %, m20 73 %.

## 4. Changes on 2026-12-22, 13:59-14:19

Method **[measured]**: every `*.jsonl` under `/Users/Shared/semio-store/v1/origins/*/segments/` modified since 13:59, records with HLC milliseconds in the window. 0 unparsable lines. Times are the writer's, not the moment a given worker applied them.

- 51 events: 50 put, 1 delete.
- By origin: g1-server 38, g1-m15 12, g1-m20 1; all others 0.
- By top folder: `✏️s` 18, `.🧬semio/🦑️repo/🎫️tickets` 12, `🧰️framework` 12, `.🧬semio/🦑️repo/🚧️blockers` 8, `🌎️hub` 1.
- Implementation closure (union of 5 210 files over the 10 entry receipts in `.🧬semio/🦑️repo/⚡️cache/implementation/*/`, hub copy): **1 hit**, `🧰️framework/📦️packages/🟦️typescript/package.json` (g1-server, 14:18:08, content hash changed; a stamped file). No write to a path the receipts record as absent.
- Bursts: 23 of 80 windows of 15 s had any change; 1 of 80 had a closure change.
- Hub promotions in the window: 19, all `commit / nothing-staged`. Since about midnight (14 h before 13:59): 368 `nothing-staged`, 23 `green`, 60 `blocked`, 1 `lock-timeout`. No entry pointer moved inside the window (kernels last at 13:22, door at 07:38).
- Not counted: unjournaled writes on any machine, and listing changes beyond the absent-path check.

## 6. Build of F1-F3 (not landed)

Delivered outside the tree on g1-server: `~/.local/share/semio/serving-fix/` (`README.md`, `manifest.json`, `files/`, `rustc-withholding-proposal.md`). Built in the clone `~/.sv`; 12 files changed, 13 new. Role watch sets and arrival order: see the README there; the sealed proof thread and its module are now declared loads of the agent. Lands after the native promotion of 2026-12-22 together with the readiness change.

The package was extended after review; its `README.md` is the current statement of changes, tests and costs. It replaces the counts first written here.

- The proof thread ran the live, unsealed file in a sealed process (reproduced: an edited thread certified itself). It now runs the captured Source of the same snapshot, shown by a kept test that promotes a probe entry into a private store and starts it through the snapshot loader.
- Also fixed: a job starts only on a proof taken after its preparation; the remembered cut answers status only; the promotion is bounded with its process tree; only the current cut is published, in order; the waiting cut is the newest; case-only renames refuse; proof outcomes are logged in EN and DE.
- Tests: 13 existing files 147 pass / 5 fail / 4 skip on the base and 157 / 5 / 4 after, the same 5 failures.
- A proof costs about 2 s per job start on the hub, more under load.
- Native release contracts: none of the seven files changed. Sealed closures: all 9 kernels and, through `🔀️partition/📌️retention`, the door; landing needs one verified promotion of every entry.
- F4 (rustc not withheld) is not built; it is written up as a separate proposal.

### Does F2 explain m11's "promoting 0 s" for 6 minutes?

**[code]** It can, under one condition. With the old port, `promoting 0 s` at every tick on an unchanged current cut means `observe(current)` was `undefined` each time: a flight for another cut was running and further ones were chained behind it (`flight.done.then(() => promote(cut))`). A finished flight for the current cut would have read `sealed` or `promotion-failed`. So a backlog of obsolete cuts explains it if m11's cut held still. **Not verified**: m11's replica cut and processes are not readable from here. A single hung promotion (the 300 s limit kills only the direct child) would print the same. After F2 no backlog can form, and the record shows the age of the running flight instead of 0 s, so a hang would be visible.
