# RGC: why a lifted worker collapsed its register and published loose objects (13 Dec 2026)

M = 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree, R = M/🔁️replica

## What the counters count
- `files` (attest) = live non-delete rows of the replica's own applied register, `.git/` included (R/⚙️engine/🦀️.rs `register`, `ManifestDigest::of`). `expected` = `files` + live shared head rows the register lacks. `manifestRows` = live shared manifest rows after `proof_row`/`shared()` (R/⚙️engine/🧾️proof/🦀️.rs `manifest_rows`), the fleet head.
- g1-server attests 352-356 k: the head has 352 249 non-`.git` paths (bootstrap `worktree-400c2d4908b4dd62.entries`: 352 249 rest, 3 225 loose objects, 172 other `.git`). A worker registers the head plus every loose object it applied or wrote itself (m15 about 103 k, m03 about 500 k, so 455 k / 852 k). Both are right; they are different sets (shared head vs head plus local loose rows). Never compare `files` across workers.

## (a) Register collapse and basis reset: the lifted daemon was no longer the lifted code
Evidence (store, read only):
- m15 activity.json: new daemon (flight 72, 7b29135a) restarted 10:57:04 (`startedMs`), last activity write 10:57:39, stage pause 40281/352498 (the manifest proof pass of `judge_loaded_manifest`/`start_proof` after the restart; `proof_withhold` held publishes).
- From the 10:59 probe on m15 attests no `expected` and no `manifestBasis` (fields do not exist in the old code), `files` 365 k -> 103 k, and today's attest.json says `code = daemonDigest = 390aea27ee50` with `fallback {guard: code-fallback, source: snapshot, reason: "the worktree code does not start: exit 70"}`. 390aea27 is the sealed boot 32 (coordination 00:21), older than LFT-3b (flight 66), the lift resync and the receive-only compare. m03 never restarted: code 7b29135a, basis journal, no fallback.
- Mechanism (R/🛟️supervisor/🟦️.ts `child`/`attempt` returns 70 when the worktree code fails its self-check or import; R/🥾️entry/🟨️.mjs boot ladder lines ~990-1050: without a last-good code it runs the newest intact sealed snapshot, here boot 32, with no floor). The old build attests `publishCode 2`, which was both `currentPublishCode` and `minimumPublishCode`, so (1) lift-check/`retirementWatchVerdictV1` and (2) every receiver treated it as a current publisher. It saw the lifted record, un-parked and walked its half-applied tree: the shape of the m14 incident (register rewritten by its old rebaseline/forget pass, 114 puts at 11:00:22).
- Why exit 70 on m15 is not proven (its disk is not readable from here). The new engine itself does not collapse: engine scenarios for lift, compare, register lag, receive-only pass all green, and m03 on the same code shrinks only by absorbing loose objects (0 puts since 10:32:42, attest 11:25: files 822 559 expected 822 560, basis journal, `audit-puts.py g1-m03` sent 0).
- I could not reproduce a collapse with the lifted new engine in a test (it restores rather than forgets: `compare_step` queues every dropped row, queue counts it). That is also why the observation "queue 0 while files fall" fits the old code, not `compare_step`.

Fix (level 3 of the publish floor, schema first): `PublishFloorPolicy` in M/🎣️tiers/🧬️schema/🔣️.json: `minimumPublishCode` 2 -> 3, `currentPublishCode` 2 -> 3 (description EN/DE names level 3 = lift resync + loose-object framing rule). Effect after install:
1. Every applying replica (server and new-code workers) holds the events of an origin that attests below 3, so an old sealed snapshot that the boot ladder falls back to can publish nothing that is applied (finding `publish-held`), whatever its tree looks like. A lifted worker that falls back is therefore harmless instead of m14/m15.
2. `retirementWatchVerdictV1` / `retirement_watch` (and lift-check.py via publishCode) refuse to lift a worker whose code is below 3 (reason `publish-code`).
3. Consequence to know: until each worker runs the new daemon it attests 2 and its events are held (it keeps receiving; retired workers only lose their new-path puts for the time; m03 publishes nothing yet). g1-server holds m03's later publishes until m03 took the new code.

## (b) The `.git/objects` "changed bytes" puts
- Same objects, other zlib framing, proven on the real store: for the 16 paths of `watch-m15-lift.log.txt` the head blob (m02, m08, m18) and m15's blob both inflate to identical bytes; compressed sizes differ by 1 to 250 bytes (55/56, 1162/1408, 9100/10896, 127/132 ...), zlib headers 7801 in both. The path is the object id, so the content is the same object.
- Loose objects are in the shared scope (published, absorbed by kept packs: `absorb_loose`, `loose_held`; only pack deletes are publishable, `retire_allowed`). The bug is not that they publish, it is that an existing head is overwritten: in `publish_paths` (R/⚙️engine/🦀️.rs) the loose-object branch treated only equal sha and size as touch. Another framing fell through to the echo, stale-base and publish code and went out as an edit; the rebaseline restore branch is skipped for `.git/` (`!path.starts_with(".git/")`), so even a receive-only pass let them out.
- Fix: in the same branch, a loose object with a live head put and a local file that passed `objectsum::damaged` (inflates to its name; `unchecked` > 4 MiB excluded) is the head: the row takes the local sha and bytes at the head's hlc, the path leaves the queue, nothing is published, the next walk finds row == file. The TypeScript replica has no `objectsum` (no inflate check), so it has no twin of this rule; the Rust engine is the live one.
- Test (red then green): `a_loose_object_with_another_zlib_framing_of_its_head_is_never_published_as_an_edit` in R/⚙️engine/🧪️tests/🦀️.rs (a registered object and a still queued object, local file reframed with an extra empty stored block). Red before the fix: `published 1`. Green after.

## (c) Will m03 publish deletes or stale content when it converges?
- Deletes: no for `.git/objects` (`retire_allowed`: only authorised pack stems), no for anything but a vanished file whose row exists; the content compare (`compare_step`, hashes every non-`.git` row) drops and re-queues rows whose file is missing or differs before the marker is lifted, so a delete needs a file that disappears after the lift. The delete breaker (1000 in 60 s, 30 % per directory, vacant root) stays. No RISK for m03; observed 0 puts and 0 deletes for 53 minutes.
- Stale content: non-`.git` paths are compared by hash, restored from the head with the old bytes kept under `lost/`. The only publish risk left for m03 on flight 72 code is exactly (b): reframed loose objects (equal content, not destructive). On probation a receiver refuses such a put and re-retires m03 (a stop, not a loss). The (b) fix removes it once installed.
- m03 stays on flight 72 code until the next flight; it attests level 2 and, after the install, the server holds its events until m03 runs level 3.

## Verified by
- `repo cargo ... test -p semio-framework-replica-engine --test scenarios`: 125 passed, 0 failed, 11 ignored (new test included; red run 1 published before the fix).
- `repo cargo ... test -p semio-framework-replica-tiers`: 23 passed.
- `python3 -I M/🎣️tiers/🧪️tests/🐍️.py`: 107 vectors, 0 mismatches (oracle now reads the floor from the schema; new vector: level 2 is kept under floor 3).
- `repo test-file` tiers 🟦️.ts: 260 pass, 1 fail (the pre-existing "checked-in project settings register the hook command" test, not touched), replica `🕳️absent.ts` and `🚪️publish-gate.ts` pass.
- daemon `--lib` (asserts the attested level equals `current_publish_code()`): see coordination line.

## Not done / open
- Why the new daemon exited with 70 at 10:57:39 on m15 (self-check or import of its half-applied worktree code) and why the old code's pass dropped 350 k rows: m15's disk and the old snapshot's behaviour are not readable here. The level 3 floor makes it harmless; the boot ladder still prefers the newest intact snapshot without a last-good code (R/🥾️entry/🟨️.mjs). A later hardening: never fall back below the last code that ran (record the running digest as last-good before the first lift).
- TypeScript twin of the loose-object rule (needs an inflate check there).
- Not run against a real worker; no cargo during a flight; flight 73 must carry the files below.

## Files (INSTALL REQUEST RGC)
- M/🔁️replica/⚙️engine/🦀️.rs
- M/🔁️replica/⚙️engine/🧪️tests/🦀️.rs
- M/🎣️tiers/🧬️schema/🔣️.json
- M/🎣️tiers/🧪️tests/🧫️fixtures/🔣️.json
- M/🎣️tiers/🧪️tests/🦀️.rs
- M/🎣️tiers/🧪️tests/🟦️.ts
- M/🎣️tiers/🧪️tests/🐍️.py
- M/🔁️replica/🧪️tests/🕳️absent.ts

## RGC-2 (boot floor, exit-70 reason, TS parity)
- Entry (R/🥾️entry/🟨️.mjs, bootVersionV1 37 -> 38): `pinFloorV1`/`aboveFloorV1`, floor = createdMs of the code the store pins; last-good, local snapshots and store offers older than it never run; no readable pin = no floor; nothing at/above floor starts = state.reason "...stays stopped". `startFailureV1` appends the supervisor's start-failure reason to the exit reason.
- Supervisor (R/🛟️supervisor/🟦️.ts): child writes `.cache/f/boot/start-failure.json` before exit 70/71.
- Exit 70 cause from code: `selfCheckV1` imports every worktree module and validates every schema/texts JSON; a tree under apply (torn file after a lift requeue) fails it. Now visible in the attest `fallback.reason`.
- TS parity (R/🟦️.ts `looseSoundV1`, node:zlib + sha1, in `publishRoundV1`), tests R/🧪️tests/🪨️loose-framing.ts (pass), loose-equal, loose-drain pass; loose-local 1 fail in `absorbLooseV1` untouched by me, not verified pre-existing.
- Entry suite 59/0 (new: floor test, start-failure e2e). Not run: TS loose test red without fix.
- Files: R/🥾️entry/🟨️.mjs, R/🥾️entry/🧪️tests/🟦️.ts, R/🛟️supervisor/🟦️.ts, R/🟦️.ts, R/🧪️tests/🪨️loose-framing.ts, R/🏃️daemon/♻️retirement/🧪️tests/🦀️.rs
