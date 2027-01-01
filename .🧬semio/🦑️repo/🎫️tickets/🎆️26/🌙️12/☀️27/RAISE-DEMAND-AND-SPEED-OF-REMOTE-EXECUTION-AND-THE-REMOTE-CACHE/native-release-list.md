# What this ticket owes the next native release (30 December 2026)

> **FIRST RULE FOR EVERY NATIVE RELEASE, not only the sync (coordinating session, 31 December 2026, 14:40; evidence `../LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE/one-machine-only.md`): the command `repo` and the sync program are ONE file.** Once one Mac runs a new file, a published record of it approves itself after 30 minutes and every machine takes it, the silent ones too, without asking anybody and without looking at the holds. A sealed copy whose source equals live is taken at once. A newer sync program looks for its seal every 60 s and then starts to send what lay unsent: about 6,300 files on g1-m06, m11, m17 and m20.
> So: compile and test on a worker, but do NOT publish, do NOT run the usual install of `repo` anywhere, and never let live be exactly the source a sealed new build was made from. Landing Rust source alone spreads nothing as long as the store holds no sealed program beyond the ten of 20 to 24 December (corrected 14:45; check: `python3 -I ../LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE/sealed-programs.py`, exit 1 = stop). Exception, not yet asked: a machine with `native/build.json` builds the program from live by itself. No stage named self-check-… lands. First Mac later: g1-m14, by hand.

> **CONDITION, 31 December 2026 (worker-readiness, by word of the coordinating session): the hold on `native` is lifted on no machine before `a-plain-store-is-no-leftover-stage` is live and has arrived there.**
> While `native` is held and out of date, the readiness role starts no other stage (tried on live's loop with fake ports). Once it is lifted, the role runs `repo tools setup all`, and today's rule there takes the plain Rust store `.cache/b/r` for a leftover and removes it when nothing uses it at that moment. In danger: g1-m02, m08, m10, m11, m14, m17, and every machine that builds itself a plain store by then. Page: `../EVERY-WORKER-READY-AND-SELF-HEALING/an-active-store-is-taken-for-a-leftover-2026-12-31.md`.

## First reason for a new sync program: a machine that cannot send stops reading (31 December 2026, worker-readiness)
The installed program works in one loop. Sending has no time limit, and every file that could not leave is tried again in each round; after that, reading and applying get 0.5 s (4 s when 2,000 entries wait). The times are compiled in. On live the rule is written already: reading may take as long as the last sending step took, up to 20 s (`follow_budget`, `🏃️daemon/🦀️.rs`).
**Example, measured 31 December, 05:41 to 05:45:** g1-m03 with 249 stuck files: a round of 335 s, 322 of them sending, 63 minutes behind. g1-m15 with 349: 245 s, 201 sending, 61 minutes behind until one round read the rest. The other receiving machines: under 2 minutes, g1-m18 nine. Edits made on a machine that lags overwrite newer texts of others (change-sets, `overwritten-without-a-base-2026-12-31.md`).
Read in the text of 21 December, 00:17, the last before the seal; that the installed program is this text is inferred. Not tried: the new rule on such a machine. Page: `../EVERY-WORKER-READY-AND-SELF-HEALING/two-machines-an-hour-behind-2026-12-31.md`.

These files are included by the native program. A stage must not change them; they go in with the next native release, together, and that release is the user's decision.

## Second reason for a new sync program: arriving texts replace unsent ones and tear pairs apart (31 December 2026, change-sets)
- **Effect, measured by worker-readiness:** since 07:03 arriving texts took the place of unsent local ones on seven machines: g1-m02 128, m11 64, m17 64, m22 38, m06 35, m20 34, m03 6 (m08 not counted yet). The old texts are kept beside the tree, but the files that belong to them stay. So g1-m11, m17 and m20 cannot seal their tools: a file asks its neighbour for a name the arrived text does not have.
- **Cause** (read in the program text of 20 December, 23:19, the last before the seal; that the installed program is this text is inferred): `replaces_local` in `🛬️engine-follow/🦀️.rs` counts a local text on a machine that restarted receive-only as an old leftover, whenever it was last written before that restart, and replaces it. It neither joins the two nor asks whether anybody ever published it.
- **Already in the next program, first half:** `unpublished` on live: bytes that no journal knows are work only this machine holds, never a leftover. They are joined line by line; if that fails, the local text stays. Exception: a restart from the common state ordered by a person.
- **Still missing, second half: pairs.** Wanted, on the receiving machine:
  1. Before an arriving text is written, ask whether the local text at its place is unpublished. If it can be joined, the joined text is written and named as such.
  2. If it cannot, the arriving file waits, and with it every arriving file that needs it or that it needs (same change set if one is named, else by the imports of the closure). What waits is reported with both machines and the reason; nothing local is moved.
  3. The other way round as well: never lay one local file aside while an unpublished local file that imports it stays. Lay the whole set aside or none of it.
  4. What waits is not asked for again in every round, and a person can end it for the whole set: keep mine, take theirs, join.
- **Test cases to write first:** a pair of which one half arrives; both halves arrive ten minutes apart; a clean join; a clash in one of three files; a restart ordered by a person.
- **State:** second half not written. First half stands in the text, not yet green there (see the entry of 31 December, 05:10).
- **Until then:** `fast-landings` asks before each landing whether a receiving machine holds an unsent text for one of the files (`~/.local/share/semio/own-unsent-texts/`), and torn pairs are joined by stages (`both-checkout-readers-stage` is the first).

## Every carried job leaks its build lane (31 December 2026, lean-builds; near the top by word of the coordinating session)
- **Fault:** the native front writes `t/lane.ledger` into each lane before a build, and its own check refuses to remove a lane that holds a file of that name. So no lane it has built in is removed, by no native way, and nobody is told. Measured on g1-m17: the lanes of three finished jobs were still there up to 14 hours later, one of them from a job that ended with 0.
- **Repair:** `a-used-lane-is-removed-with-its-receipts-stage`, 10 files, `stage-sum.py` 503a32d23abc9f8ea88167c815d93509f3709633c2afc0cac9aa857b1c6ca236. The receipts are published first, then the lane goes, as in TypeScript. What was kept for safety stays kept (links, unreadable entries, scan limits, target bindings, conflicts), and `release` now says which lane stayed and why.
- **State:** written and read through by me, NOT compiled, no test run. It needs a compile and its Rust tests on a worker.
- **Overlap:** `lane-hold-native-stage` changes five of the same files, `native-lanes-stage` two. Whichever comes second is laid anew.
- **Open for machines with lane images (g1-m21):** removing a mounted lane empties it, but its mount point stays; and a `.fseventsd` at its top may count as unreadable, so the lane stays. The image itself is let go by `images-of-gone-lanes` or the entry of 05:45 below.
- **Until the release:** two TypeScript stages, one in which a carried job takes its lane with it, one that lets idle lanes go where many images are attached.
- Page: `../FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/native-front-never-removes-a-lane-2026-12-31.md`.

## 1. The offload test file is red on live for two reasons

Test file: `📚️library/🏗️build/🌐️remote-execution/🚀️offload/🧪️tests/🟦️.ts`. All three changes are needed, otherwise the file stays red after the release.

| File | Change | Cures the test |
|---|---|---|
| `📚️library/🏗️build/🌐️remote-execution/🚀️offload/🧬️schema/🔣️.json`, `definitions.Policy.properties.deadline` | add the property `"wasmLinkedFloorMilliseconds": {"type": "integer", "minimum": 1}` and its name to `required` (the policy carries it already: 900000) | "the policy and the messages validate against the closed schema…" |
| the same file, `messages.en` and `messages.de` | `"reason.start-code"`: EN "the change touches code a machine runs at its start, so it is tested here only"; DE "die Änderung betrifft Code, den eine Maschine beim Start ausführt, und wird deshalb nur hier getestet" | "the reasons are one closed list…" |
| `🧰️framework/🔨️modules/🏃️process/🏗️build/📈️metrics/📇️catalogue/🔣️.json` | add beside `exec.decline.pin-failed`: `{"id": "exec.decline.start-code", "kind": "counter", "unit": "count", "scope": "origin", "source": "offload-reasons", "label": {"en": "Offload declined: start code", "de": "Auslagerung abgelehnt: Startcode"}}` | the same test: it asks for a metric of every reason |

Checked on 30 December at 16:13: `start-code` is the only one of the 43 reasons without its texts and its metric.

## 2. Further entries

- The waiting line of our own queue must stay out of the stored compiler text (native side of `queue-lines-are-no-other-result-stage`).
- The version question of python and bazel as a light question to the tool, as uv has it.
- `draining-row-is-not-a-second-worker-stage` (Rust).
- `spec-outer-booking-is-read-2026-12-30.md`.
- `repo remote-cache status`.
- **A worker names its own state also during a long sync round** (added 30 December, final text 19:57). The record `.cache/f/replica-cut.json` counts as missing after 30 s; then every test file is handed back. Effect: 409 of 470 refusals "replica-behind" from 28 to 30 December.
  - The workers run the native sync (measured by change-sets at 18:15 on 14 machines: 13 run e13d499a of 21 December, g1-m16 runs 48ceffa6).
  - The cure stands in the source: `LiveCut::beat` (`🏃️daemon/🩺️report/🦀️.rs`), committed 23 December, 04:03. Nothing to write, only the release. That e13d499a lacks it is inferred from the dates; 48ceffa6 was not checked.

## From change-sets, 30 December, 20:52: a booking names its own limit, and the relay behind it

**For everybody who adds a field to the ledger of bookings:** the readers in the installed programs are strict, TypeScript and Rust alike. A booking with a field they do not know counts as foreign or is left out, and whoever waits with it is passed over. So EVERY new field in a booking has to wait for the native release and cannot go with the trial of the installed programs. Lines: `a-booking-names-its-limit-2026-12-30.md` (ticket LOGICAL-CHANGE-SETS…).

Order, each needs the one before it:

| | Stage | Files | stage-reach | Held by |
|---|---|---|---|---|
| 1 | `a-booking-names-its-limit-stage`: optional `limitMegabytes`; the guard takes it as one more minimum, it can only lower the limit | 15 | STOP: contract 1, native 2 | native release |
| 2 | `relay-books-alone-2-stage`: the hub's relay as a lasting service, limit 4,096 MB; ends the 72 stops as an unknown process | 7 | STOP: worktree 4 | 1, and the user's yes to 2b |
| 3 | `relay-books-and-archive-is-bounded-2-stage`: the archive for new machines in a process of its own | 19 | STOP: worktree 11 | 2, the same yes, and one real build measured at night (1.7 GB of its growth are unexplained) |

Checksums (sha256 over the sorted lines `path`, NUL, sha256 of the file; first 16 characters): 1: `b00b9119cbd6d8f1` (15 files), 2: `aa33086bd9e4161c` (7 files), 3: `085e7271236a2ce2` (19 files). Tests and types of all three: not run. A known limit of 1: a nested call under an inherited booking has no row of its own in the ledger, so a limit it names is lost; the schema says so.

**Two wishes from lean-builds (30 December):** publish the waiter's own floor and reason (the published queue is judged by the publisher's rules, so a call that "fits" there can wait for ever on its own). Say loudly, in the waiting line and in the published record, when the checkout's policy is not taken and the built-in one (floor 20 %) is used instead.

**From lean-builds, by decision of the main session (30 December, 22:28): inline scripts are booked by their need.** `python3/py -c` and `-`, `node/bun -e --eval -p --print` become the operation `tool-query` (minimum 256 MB) instead of `command` (1,024 to 2,048 MB); measured peaks 6 to 79 MB. Files: the tool registry `🧰️tools/🔣️.json` and the operation in the build policy; the texts stand in `~/.local/share/semio/small-calls-have-their-lane-stage` (take only that part; the 256 MB lane of the same stage is retired). It is a contract file of the installed `repo`: the hub's program of 22 December reads it, other programs were not tried.

**From lean-builds, 31 December, 00:59: a session of the MCP server ends within seconds of its client.** `🔌️mcp/🛡️front/🧭️supervisor/🦀️.rs`: `notifications/cancelled` takes a request only out of the queue, not out of `inflight`; after the client's end the relay waits until nothing is in flight, at most `drain` = 600 s. So a cancelled call that is never answered keeps the relay, the front, the server and their bookings for up to ten minutes. Wanted: a cancelled request leaves `inflight` too, and `drain` becomes about 5 s. The language-neutral table of five cases stands in the last section of `../FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/the-light-front-is-the-only-way-2026-12-30.md`; how it was seen: `a-session-without-tools-2026-12-31.md` there. Not urgent: the real server answers cancelled calls once their work ends (read, not run).

## 3. Held stages of 31 December: files that Rust takes in with include_str!

Both lie in `~/.local/share/semio/`. Their behaviour parts land without them; nothing has been tested.

| Stage | After | Files | Why it waits |
|---|---|---|---|
| `an-error-in-sending-has-its-own-name-NATIVE-HOLD-stage` | `an-error-in-sending-is-counted-stage` | `📚️library/🏗️build/🌐️remote-execution/🚀️offload/📐️policy/🟦️.ts`, `📚️library/🏗️build/🌐️remote-execution/🚀️offload/🧬️schema/🔣️.json`, `🔨️modules/🏃️process/🏗️build/📈️metrics/📇️catalogue/🔣️.json`, `🔨️modules/🏃️process/🏗️build/📈️metrics/📇️catalogue/🗜️runtime/🔣️.json`, `🔨️modules/🏃️process/🏗️build/📈️metrics/🛰️collector/🧬️schema/🔣️.json`, `🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧬️schema/📊️fleet/🔣️.json`, `🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧬️schema/📊️fleet/🗜️runtime/🔣️.json`, `📚️library/🏗️build/🚢️fleet-status/🧬️schema/🔣️.json`, `📚️library/🏗️build/🚢️fleet-status/🧬️schema/🗜️runtime/🔣️.json`, `📚️library/🏗️build/🌐️remote-execution/🚀️offload/🩹️offer-error/🟦️.ts`, `📚️library/🏗️build/🌐️remote-execution/🚀️offload/🩹️offer-error/🧪️tests/🟦️.ts` | a new decline reason needs its texts and its metric; until then the unit is counted as `infrastructure` and the row's detail begins with `offer-error: ` |
| `waiting-questions-have-their-metric-NATIVE-HOLD-stage` | `waiting-questions-are-no-misses-stage`, then the stage above (same catalogue files) | `🔨️modules/🏃️process/🏗️build/📈️metrics/📇️catalogue/🔣️.json`, `🔨️modules/🏃️process/🏗️build/📈️metrics/📇️catalogue/🗜️runtime/🔣️.json`, `🔨️modules/🏃️process/🏗️build/📈️metrics/🛰️collector/🟦️.ts`, `🔨️modules/🏃️process/🏗️build/📈️metrics/🛰️collector/🧬️schema/🔣️.json` | the metric `cache.remote.ac.wait`; the waits are counted on each machine without it |

## Carried jobs get lanes of their own (31 December 2026)

- What: a field or flag in the request of `repo cargo` that gives a carried job its own workspace key, so carried jobs can share a warm lane without ever meeting a build of the checkout.
- Where: `🏗️build/⌨️command/🦀️cargo/🛤️session/🦀️.rs` (`place`), `📥️request`.
- Why it waits: Rust front, native releases are held. Until then `--fresh-lane` stays; leaving it out would allow a false green.
- Together with it: `📥️receive` sets every file of the carried tree to "now" (build scripts without `rerun-if` go by file time).

## `cache-disk-is-declared` (from fast-landings, 31 December, 04:55)

- What: the tool server declares the read-only command `cache disk`; without it no native repo can be built.
- Where: `🔌️mcp/🖼️assets/🏗️build-surface.json` and its test fixture; both are native inputs (stage-reach: STOP native 2).
- Stage `cache-disk-is-declared-stage`, 2 files, sum 79f06e0bb03d0a0b24e331b97347c11a8cb610c697bb6d537dda1f0fc6ddd344, fits live.
- Papers: `flag-contract.test.ts` OFFICIAL yes, 3 of 3 cases (04:38); no TypeScript changed; would-promote: nothing of it is promoted. Not run: its red side, a native build.
- Lands together with the release, not before (word of the coordinating session).

## `a-partial-sum-says-so` (31 December 2026, 05:10)

- What: `repo fleet status` never shows a sum over part of the machines as the fleet's: "(partial, 7 of 22 machines; 13 not reached, 2 without figures)", in German too, and `rates.partial` in `--json`.
- Why: the "before" figures of 31 December, 04:22, were those of seven machines.
- Stages, both together with the release and not before: `a-partial-sum-says-so-stage` (10 files, sum 2b0bc4e4…; its schema is compiled into the program) and `a-partial-sum-says-so-NATIVE-HOLD-stage` (6 files, sum fdfdc779…).
- With the first one alone the installed program would go on showing the wrong sum, without an error (read in the code).
- Not run: everything but syntax. Three test files wait in the light line; `🧪️tests/🗜️runtime` is expected red, as on live. Overlaps and doubts: `a-partial-sum-says-so-2026-12-31.md`.
- Until then use `fleet-day.ts` in this folder for whole-fleet figures.

## From change-sets, 31 December, 05:10: a file without a base overwrites newer texts of others

- **Effect, measured:** 389 files in seven days, 6,805 lines of other machines; on 31 December from 04:14 to 04:29 g1-m10 sent 16 such files, four needed a mend on live, one of them dropped a protection of the site promotion.
- **Cause:** when a version arrives over a file edited locally, the program keeps the local text, marks it "not verified" and sends it without a base (`🔄️engine-refresh/📮️publish/🦀️.rs`, `🛬️engine-follow/🦀️.rs`). Receivers take a file without a base over anything.
- **Cure:** a merged file names the version it was merged with, a kept file the version it was written on; receivers hold a file without a base when it lacks the other's edits (rule and vectors: `puts-without-base-2026-12-28.md`). Already in the text of the next sync program, not yet green there.
- **No way round with the installed program:** the hub can only see it and tell the authors. Page: `overwritten-without-a-base-2026-12-31.md` in LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE.

## From lean-builds, 31 December, 05:25: two stages for the `dependencies` partition

- **Decision of the coordinating session (31 December):** a host that cannot hold the image may use the folder kind, as eight machines do today. The missing brake is to be closed, not accepted: a check DURING the install that stops at 4 GiB free. **That brake is not written yet;** today's stage checks only before each install.
- `dependencies-size-stage` (18 files, sum a5676efb0b47fd5c94bc3312bc6c0d6a547c31603d56e8cf49789d6e6dd9158a): asks a tight host for 16,924 MiB instead of 27,890. Reach: 1 contract file, 3 files built into the program.
- `dependencies-frees-itself-stage` (15 files, sum 6fc8e761b92de896bb4926d3fbf60ee7524c022e8dcc1c4d2496da5b24fe9bf3): clears a full partition before an install. Reach: 1 file built into the program. Both change `📦️dependencies/💾️storage/🟦️.ts`, so the second needs a merge after the first.
- Rebased 31 December, without conflict. Their own tests wait in the light line (4 and 3 files); types and would-promote not run.
- Not urgent: no machine is known that it would let in today. Pages: `dependencies-size.md`, `dependencies-frees-itself.md` in FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS.

## From lean-builds, 31 December, 05:45: the native collection forgets the images of removed lanes

- `🚰️gc-once/🖼️images/🦀️.rs` has `retire_idle`, which detaches and removes the image of a lane that is gone. `collect_once` never calls it, nor does anything else (searched). Effect: images stay attached after every one-time lane until the machine reaches 32 and refuses all jobs (g1-m21, 31 December, 05:25:58).
- Wanted: one call in `collect_once`, and one where a one-time lane is released; before it, the same guard as in the TypeScript stage `images-of-gone-lanes-are-let-go` (nothing is judged while the home image is not attached). Not written.

## From lean-builds, 31 December, 06:00: a lane's record belongs outside its image

- `lane.json` lies inside the lane's image. So a lane whose image is detached has no record: the pool cannot choose it, and `reap_orphan_lanes` removes it. An idle lane can therefore only be removed whole when too many images are attached, and its warm content is lost.
- Wanted: the record beside the image, read by both programs, and a lane that is not attached counts as idle, not as an orphan. Then idle lanes can let go of their image and keep their content. Not written. Matters only for Macs whose Rust store is an image (today g1-m21).

## From change-sets, 31 December, 06:22: a path live has removed is not asked for in every round

- g1-m18 has 51 files it wants to send as new ones. 46 of them git once had and live has removed or renamed (for example norm's `change-load-case-horiz-variable`, now `change-variable-action-horizontal`). No journal names them, so the program asks git's whole history for each of them in every round and never comes to an answer it keeps. Cost there: about half a minute a round (coordinating session's estimate); sending took 43 to 100 s a round for all 51 (worker-readiness).
- Wanted: the answer is kept per path and content until the path or git's head changes, and a path that git had and live lacks is told to the machine once, as "removed or renamed on live, kept here only", instead of being tried again. It is neither sent nor deleted by itself.
- Not written. Evidence: `LOGICAL-CHANGE-SETS…/never-sent-origin.py m18` (reads only). g1-m15 (349) and g1-m03 (261) have none of these; there the files are really new and only the slow question holds them.

## From change-sets' tool-file review, 31 December, 14:04: private keys leave a machine unchecked

- **Open on live (read, not tried):** (a) replica publication sends a file that begins like a private key to the hub store and every worktree; (b) `cargo carried --source=<folder>` sends all files of the folder to the content store and a worker; (c) the mesh read verb (`🕸️mesh/🧺️lost/🟨️.mjs` `lostReadV1`) hands a named worktree file to another machine. None looks for a key.
- **Stage for (a):** `m03-tool-private-key-publication-NATIVE-HOLD-stage` (9 files, sum dcec3091036b4bac53eb727a1d38c37a5bce33f2c2462423d64815bc97ce4042), after `m03-tool-private-key-capture-stage` (clean, 6 files). The blob store refuses in Rust and TypeScript, the file stays on the machine, the rest of the round is published, no deletion is sent. Reach: 6 Rust files, 6 of `🤝️shared-worktree`. Not compiled, not tested.
- **Not in any stage:** (b) and (c). The author's cure for (c) is a larger rework of the read verb with a mesh version.
- **Clashes with `next-binary-*`** (speed, counter, rounds, trace): `🔄️engine-refresh/📮️publish/🦀️.rs` and `⚙️engine/🧪️tests/🦀️.rs`. The engine tests are also changed by `one-intent-lets-old-packs-go-stage`, `🔁️replica/🟦️.ts` by `replica-loads-again-stage`. Join, do not replace.
- **Known after landing:** a losing version that is a key cannot be recorded, so its path stays stuck or is retried until the key is moved. Path by path: `g1-m03-tool-files-judged-2026-12-31.md` in LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE.

## From worker-readiness, 31 December, 14:32: the clean-up finishes what it set aside, and takes idle lanes before the store

- **Why (measured on the hub today):** at 12:22 the emergency step renamed the whole Rust store, deleted 4.94 GiB, ran out of time and left up to 12.5 GiB lying for more than two hours, while the whole fleet stood for lack of 4 GiB. The unit store, which saves work, went first; the idle build lanes were left.
- **Stage:** `what-was-set-aside-goes-first-stage` (7 files, sum 2de343338c7c…), mesh program. Leftovers go before every partition, also when the lease directory cannot be read (nobody can lease a renamed folder); idle lanes go before the whole store. Open files, mounts, attached images and a changed identity still protect as before.
- **Never land it alone:** it keeps version number 41, so a running helper could install it by itself. `mesh-42-stage` waits and changes the same 7 files without any of these points. Join both into one mesh version with a new number, then release that.
- **Tests, by hand in a protected copy:** the new cases pass; against live's program they fail as they should. 5 of the 25 emergency tests fail, and the same 5 fail on unchanged live; they are about mounted volumes and ending repository processes. They must be green before a release, because this program deletes.
- **Known gap:** if clearing idle lanes already reaches the target, a leftover still waits for the ordinary round and its hour.
- **Not run:** types, official tests, a real clean-up, Windows, Linux.
- **Page:** `what-was-set-aside-goes-first-2026-12-31.md` in EVERY-WORKER-READY-AND-SELF-HEALING.

## Owed to the next sync program: it says whether it builds for itself (31 December, decided by the coordinating session)
The attester drops the reason of a check that may be repeated (`🩺️attest/🩺️attester/🦀️.rs:215`, `again: true`), so "no native code … and this machine does not build" never reaches `attest.json`. The next program publishes it. Test: a machine without `native/build.json` and without a sealed copy names this reason in `pending`. Until then source of `repo`, the sync and the dashboard crate linked into `repo` stays off live; other Rust source lands as usual.

## From lean-builds, 31 December, 14:55: growth of a lent job books as lent (found by remote-exec, read only, nothing written)

- **Gap:** a compiler above its booking asks for more memory with priority `batch`, also when its job is `lent` (`🎫️gate/🌱️growth-client/🦀️.rs:1`). Lent work then asks in the class of the owner's own builds.
- **Not one line:** `🎫️gate/📜️receipt/🤝️borrow/🌱️supplement.rs:14` accepts a supplement only with `batch`. Client and check have to change together, in one program.
- **To settle first:** the parent holds its memory while it waits. If a lent supplement waits behind every other build, two lent jobs can hold what the other needs. Test this case before the change.
- **Owner:** lean-builds. **Not urgent:** until then carried jobs get a booking that covers their largest known compiler.

## Wishes from the trial of whole sets (31 December, by the coordinating session)
- **A set in one step:** the receiver writes a set to a side folder and then renames its files in one go, so that a sync that is ended in between leaves the old state or the new one. Today 60 files are written one after the other within 5 to 8 ms (`../LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE/day-of-the-switch.md`). It needs the set named in the journal; today each file is an entry of its own.
- **Idea of g1-m02, for our small Macs:** the snapshot writes its file table while it reads instead of keeping all rows until the end (`~/.local/share/semio/own-texts-secured/g1-m02/29ac7a62…`, `visitObservedTreeV1`, option `exactInventory`). TypeScript, not native; its helper `visitObservedTreeV1` is not on live; g1-m02's text of the churn module has it (`…/g1-m02/624bf84603fb…`), so the two files belong together. Whoever takes it up must put it over a-changing-tree-is-read-again-stage, which mends the same loop.

## From lean-builds, 31 December, 15:55: growth works below a grant of the TypeScript worker (seen by remote-exec on g1-m10, 15:32 and 15:35)

- **Goes before "growth of a lent job books as lent".** Today no compiler of a carried job can get more memory than the booking: every try ends at once with `Admission(Ledger(Kind(InvalidData)))`, and the unit waits.
- **Cause, by reading:** `checked_revision` (`🎫️gate/📜️receipt/🤝️borrow/🦀️.rs`) demands a `revision` in the parent grant; no program file of the TypeScript gate writes one. The same function refuses every parent that carries `lentSinceMs`, so a lent job would fail even with a revision.
- **To decide:** either the TypeScript gate writes revisions, or the native side accepts a parent without one and proves its state another way. Two jobs that wait for each other's memory: the test case of the entry above.
- **Without a release:** see the message to remote-exec; three measured component builds on a machine replace the assumed 6,144 MB.
- **Nothing written yet.**

## Changed: native lane repair (`a-used-lane-is-removed-with-its-receipts-stage`), 31 December, 15:48

- New sum 17b85d60… (`stage-sum.py`), still 10 files. The first compile on g1-m10 was red: live's own test calls `host_disk_for_placement`, which live's code lacks. The function and its use in `🛤️session/🦀️.rs` lay in the older `native-lanes-stage` (25 December) and are taken over from there, word for word. Not compiled yet.

## No native `repo` can be built from live (seen on g1-m21, 31 December, 16:28)
The check of the smaller sync program passed all crates of the sync and stopped at `semio-framework-repo-mcp`: the catalogue row `cache disk` is neither exposed nor excluded in `build-surface.json`. Live has the same gap. Two stages have to come first in every native candidate: `cache-disk-is-declared-stage` (or `mcp-cache-disk-stage`, the same aim) and `replica-command-rows-stage` (without its two rows the program stops at its start). `operation-catalogue-repair-stage` no longer fits live; to be looked at. All are source of `repo`: held, not landed. For now they lie only in the build folder `speed-keys-1-new-folder`.

## From lean-builds, 31 December, 16:33: native lane repair tested; two old faults of the lane pool found

- **`a-used-lane-is-removed-with-its-receipts-stage`** (17b85d60…): the lanes crate compiled and ran on g1-m21 (16:29 to 16:30): 39 tests green, 2 red, 2 ignored. Log `~/.local/share/semio/lane-repair-out-lanes/cargo.log`. The second crate (unit hashes) and the compile check of the main `repo` program are still open.
- **The two red tests are live's own** (`plan_acquire` and `room_verdict` are the same text in live and stage; live's tests did not compile, so nobody saw it):
  1. A build that keeps no incremental session should take the newest idle lane of its workspace and flavour, whatever crates it was built for. The native code opens a new one. Costs disk and time.
  2. When exactly one byte is missing on the volume, the pool should report a shortage. The native code reports none.
- **Owner:** lean-builds. Not mended yet; both belong into the same release as the lane repair.

### Same repair, second crate (unit hashes), 31 December, 16:32 to 16:33

- 59 tests green, 3 red. The new test of the repair passes. Log `~/.local/share/semio/lane-repair-out-hashes/cargo.log`.
- **The three red ones are in parts the repair does not touch:** two policy names the clean-up reads are missing in the policy (`prune.capBytes`, `prune.reserveBytes`), one fixture file is not found, and one rule about when a watcher starts differs from the agreed vectors.
- Before a release these three and the two of the lane pool have to be mended, because this program deletes files.

## From remote-exec, 31 December, 16:40: two fixed sleeps per compile (read, not measured)

- About 75 ms per compile: a sampler that is joined in slices of 100 ms, and the broker's 50 ms accept poll. Page `cost-of-one-cached-unit-2026-12-31.md` in remote-exec's ticket. With 796 restored units in a row that would be about a minute. Measure first; then both wait for the event instead of the clock. Owner: lean-builds.

## Correction and repair, 31 December, 16:43: the two lane pool faults

- **Fault 1 was described wrongly above.** Real builds do take the related idle lane; the test data had a new wording (`share` is "workspace" or "owner") the native side could not read. Really missing were the kind "owner" and the source origin of a lane: the native pool could take a lane of another source.
- **Fault 2 is real:** the room was judged by the free space of the host disk alone; a smaller volume the lanes lie on was overlooked.
- **Stage `the-native-lane-pool-follows-the-agreed-rules-stage`** (2fc24182…, 3 files) mends both, on top of the lane repair. Not compiled yet; folder `native-lanes-both-folder`.

## From dashboard, 31 December, 19:29: a new `repo` changes open chats over to the light MCP launcher

- **What:** once stage B of the light front (`the-light-front-takes-over-stage`) is live, installing a new `repo` gives every OPEN chat the light launcher, each when no call of it is running. No chat has to be closed.
- **Why:** the relay watches `current.json` and `dispatch-native.json` (`🛡️front/🚪️launch/🦀️.rs` 152) and then replaces its launcher when nothing is open (`🧭️supervisor/🦀️.rs` 485 to 494); the new launcher runs B's entry. **Read, not tried.** Installed relays of today are assumed to do the same.
- **Worth:** 48 old launchers held 12.7 GB on 11 Macs at 19:28 (only the largest are published, so a lower bound). The gain per launcher with the real native server is not measured yet.
- **So:** release after B, not before, if both are near.
- Belongs together with lean-builds' entry of 00:59 (a session ends within seconds of its client).

## From lean-builds, 31 December, 20:30: the light lane of the memory gate, native side

- **What:** live's TypeScript gate lets grants held for 5 minutes or longer leave the light lane since 18:55 (`residents-leave-the-light-lane-stage`). The native gate (`🎫️gate/🚪️selection`, `🎫️gate/📖️status`) still counts them, so small requests that wait in the native program stay behind old services.
- **Stage:** `the-native-light-lane-lets-old-grants-go-stage`, sum 98cf3e699ef811bdfc4044103ebbef5f926596eaee7562a68faebd674c3197ce, 4 files. `light_lane` and `lend_lane` change together; the first alone would make large requests need about 1 GB more. `lend_lane_to_lent` looked at the age before and is unchanged.
- **Tests in it:** the ten shared cases of the resident services against the answers of the Python model, and large requests of 2,000, 3,000 and 4,000 MB that start beside four old services at the same free memory as without them.
- **Not compiled and not run yet** (quiet on the hub). Needed before the release: a compile and test run on a worker.
- **Order:** any time; it touches no file of the lane repairs.

## The board in small files (1 January 2027, dashboard session; by word of the coordinating session)
- **Why:** each new entry sends its machine's whole file; 1,412 MB a day to each Mac, about 8 MB afterwards (calculated).
- **Stage:** `board-in-small-files-stage`, 23 files, Rust in `📡️events/🗄️store` and `🚧️blockers`. NOT compiled yet, tests from 19:00 on.
- **Only together:** the installed program reads and writes the single files itself. Program, step 2 and the 20 closing marks belong to ONE day; the order is binding. Needs the word of the coordinating session and of the user.
- **Page:** `../../☀️31/DASHBOARD-AS-COMPLETE-FLEET-CONTROL-PLANE/board-in-small-files-day-of-change.md`.
