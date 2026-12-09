# result-worker-v: g1-m17 (repo-mcp) and g1-m06 (native)

## Blocker 1: g1-m17 "missing or duplicate name"
Cause (evidence, not reproducible on this tree):
- m17 runs on a different machine (host Uelis-Mac-mini), with its own replica. On this tree `membersPlan` passes for all 853 root members (probe in `🗑️generated/worker-v/probe.ts`) and the name `semio-framework-repo-cargo-request` exists once.
- m17's `view.txt` (status vs HEAD) has no line for `🏃️process/🦀️cargo/🚪️launcher/**`. On this machine all of those are `D`, so the old tracked launcher tree, including `📥️request/📦️packages/🦀️rust/Cargo.toml` with the same package name, is still on m17's disk.
- The replica journal explains it. m17 re-put the whole old tree at 08:24Z, after the 05:02 CET move (m03 deleted it at 03:42Z and again at 08:40Z). So m17 walks two manifests with one name. The old path sorts first, so the new `🏗️build` path is reported as the duplicate.
- Conclusion: a stale or partial replica on m17 (resurrected old directory). It is not a parser fault, a mid-edit file, or an old parser. Earlier result-member-b guessed the same transient move.

Code fix (`🗂️workspaces/🦀️cargo/🟦️.ts` membersPlan, `🗂️workspaces/📖️texts/🔣️.json`):
- The error is split into `cargo.member-name-missing {manifest}` and `cargo.member-name-duplicate {name, first, manifest}`. The duplicate names both colliding manifests. Both are bilingual catalog refusals.
- Test: appended to `🗂️workspaces/🦀️cargo/🧪️tests/🟦️.ts` ("a member without a package name and a name claimed twice are refused apart ...").

Fleet push:
- `repo fleet collect g1-m17 g1-m06 --what=implementation` was refused by both: "implementation is not a class this worker collects". They run old sidecar code, so I could not push them.
- To unblock m17 it needs one of:
  - its replica to drop `🏃️process/🦀️cargo/🚪️launcher/📥️request` and the rest of the old `🚪️launcher` tree, or
  - the stale-sidecar restart.
  Once it has the new code, the failure names both paths.

## Blocker 2: g1-m06 native
Cause: the failing line is "Changed lane receipt before retirement" (`cargo.changed-lane-receipt-before-retirement`), which is the only non-progress line in the 66 KB log. It sits right before `repository:command failed with exit code 1`. The English-only text means the TS path `retainLaneOutputsV1` raised it. It fires when a lane provenance receipt's mtime or ctime differs between the pre-publish snapshot and the post-publish check, even though the file, size and bytes are identical. Timestamps are not identity. A touch, xattr change or same-bytes rewrite during the pass failed the whole lane release. 170 attempts failed this way. The message also gave no file and no field.

I could not observe m06's disk, so the exact toucher is unproven. The fix removes the false refusal and makes any real one diagnosable.

Fix:
- `⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/📤️retention/🟦️.ts`: the identity is now dev, ino, size, nlink plus the sha256. New exported `retirementChangesV1` returns the differing fields. The message is now "...: {file} differs in {changed}" (`⚡️caching/📖️texts/🔣️.json`).
- Rust parity (`🏃️process/🦀️cargo/🛤️native/🛤️lanes/🦀️.rs`, both `retention.json` copies): `Identity` without timestamps, `changes`, `observe`, and a test in `🛤️lanes/🧪️tests/🦀️.rs`. **Uncompiled.** `repo cargo` now answers "Repository Cargo ingress unavailable: the installed repo is older than the checkout's Cargo contract".
- Test: new case in `🔐️retention-io/🟦️.ts`. I also fixed the stale worker `🔐️retention-io/📥️worker/🟦️.ts`: it compared `error.message` to the old English text and so failed 5 of 6 workers since the catalog migration. It now checks `RepoErrorV1.key`.

## Verification
- `repo test-file` on `🔐️retention-io/🟦️.ts`: 11/11 pass (it was 10/11 before the worker fix).
- The workspace test file `🗂️workspaces/🦀️cargo/🧪️tests/🟦️.ts` was queued behind memory pressure at the time of writing. The result is below, if it landed.
- Not verified: the Rust edit, and m06/m17 recovery, since neither has the new code.

## Files changed
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts`
- `.../🗂️workspaces/🦀️cargo/🧪️tests/🟦️.ts`
- `.../🗂️workspaces/📖️texts/🔣️.json`
- `.../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/📤️retention/🟦️.ts`
- `.../📤️retention/🧪️tests/🔐️retention-io/🟦️.ts`
- `.../📤️retention/🧪️tests/🔐️retention-io/📥️worker/🟦️.ts`
- `.../⚡️caching/📖️texts/🔣️.json`
- `.../🏃️process/🦀️cargo/🛤️native/🛤️lanes/🦀️.rs`
- `.../🏃️process/🦀️cargo/🛤️native/🛤️lanes/🧪️tests/🦀️.rs`
- `.../🏃️process/🦀️cargo/🛤️native/🛤️lanes/🧬️schema/retention.json`
- `.../🏃️process/🦀️cargo/🛤️native/🧬️schema/retention.json`
- `.../🤝️shared-worktree/🔁️replica/🟦️.ts`
- `.../🤝️shared-worktree/🔁️replica/🧪️tests/🟦️.ts`

---

# Part 2: why m17 kept (and re-put) the old launcher tree (replica root cause)

## Findings
1. The re-put went into the shared journal, so other replicas could resurrect it.
   - m17's own segment 33 holds about 5000 `put` events with `base: null`, including `🏃️process/🦀️cargo/🚪️launcher/📥️request/📦️packages/🦀️rust/Cargo.toml` (sha f0fc9d28...), at hlc 1796717845..1796718367 (08:17 to 08:26Z).
   - The predecessor of that path is m03's delete (03:42Z). The consumer rule `staleRepublishV1` (`🔁️replica/⚖️clash/🟦️.ts`) counts a put as an edit when `event.base === predecessor.sha256`. After a delete both are `null`, so a base-null re-put of old content passes as a legitimate recreate.
   - m03 had to delete the tree a second time at 08:40Z (segment 113, `kind:"file"` deletes). Those are the "cleanup deletes" in the journal.
   - I did not change that consumer rule. A base-null put after a delete is indistinguishable from a deliberate restore (`undo`, a human) by the events alone, and a fixture/Python-oracle change would be needed. The fix is on the publisher side below.
2. Why m17 published it: a hole in the publisher fence (`publishOnceV1`, `🔁️replica/🟦️.ts`).
   - `guarded(path,current)` was `current?.operation==="put"`. The "stale views never overwrite newer fleet content" fence (catch up to the heads before publishing) therefore covered only edits of paths the replica already held as a put. A path whose state was `delete` or unknown (a file back after a lost state, a restored archive, an extracted tree) was published as a new put without any catch-up, with `base: null`.
   - There was also no "file the fleet deleted that is back untouched" rule on the publisher side (only `adopt` has one).
3. Why m17 never converged afterwards, and why m06 and m13 behave the same.
   - The checkpoint cursors of m17 (and m06, m13) equal, byte for byte, the offset of the first event that carries the new `kind` field in each origin's stream (m01 99:1027192, m02 92:412438, m08 24:1251484, m10 22:135197, m11 27:1050122, m12 19:1122024, m15 6:1063367, server 304:649513, m05 8:600971). `fleet status` reports m17 38 992 events and m06 39 970 events behind (bound 2000).
   - Cause: those daemons run older code (digest 2777e3b2...). The README says a reader that predates the delete/put `kind` field "refuses such a line (closed shape) and waits for newer code". They stopped following at about 08:22Z, so they never applied m03's 08:40Z delete, and their `view.stale` is true.
   - The way out is blocked: the new code is refused at boot by the self-check ("Closed fleet event required: must match exactly one oneOf branch", `refused.json` of m06 and m17). Every event in the live store (98 287 lines of the last three segments of each origin) validates with the live `requireEventV1`, so the failing input is on the workers' own stale or mixed tree, which I cannot read from here.
   - So the old tree stays on m17 for two reasons that add up: a stalled follow (cannot apply the deletes) and an old publisher that would republish it.
4. Not the cause: the delete-breaker quarantine. m03's deletes came in bursts of at most 81 per minute, below the 1000 per 60 s policy.

## Fixes (code)
- `🔁️replica/🟦️.ts` (`publishOnceV1`):
  - The fence now guards every non-`.git/` put, not only edits of held puts.
  - When the replica cannot catch up (`!caught.level`), a put of a path that is not currently held as a put (new file, tombstone, unknown) is held back with `store-ahead` and retried, like touched paths.
  - New `staleLeftover`: when the store fold or the applied state holds a delete for the path, the file's mtime is not newer than the delete, and its bytes equal content the path's event history left or removed, the file is not an edit. A recreate with other bytes (the existing fixtures `recreated-file-after-delete-wins`, `local-edit-beats-a-remote-delete-whatever-its-age`) stays a put; a replica with no history for the path (lost state, delete older than its cursor) cannot be caught by this rule, only by the fence. Its bytes go to `lost/<hlc of the delete>/<path>` (event `overwritten`, existing schema) and it is removed locally, nothing is published. A file written after the delete is still an ordinary put.
- Reconcile path for a diverged worker: `repo ./📜️script.ts repair` (existing request, makes the daemon walk the tree) now converges extra-local files by this rule; `repo ./📜️script.ts verify` lists them as `extra-local`. No new event kind or schema field was needed.
- Test: `🔁️replica/🧪️tests/🟦️.ts`, "a file the fleet deleted that reappears untouched ... is reconciled away, never republished; one written after the delete is an edit".

## Open
- Workers on the old daemon code (m06, m17, m13) cannot read past the first `kind` event and cannot adopt the new code (self-check fails on their tree). That is the promote-p lane. It needs the old code to learn the `kind` field, or the workers' trees to be refreshed from a bootstrap archive and re-joined (`bootstrap-settle`), which I cannot do remotely.
- Test results are in the section "Verification part 2" below once the runs finish.

## Verification part 2
- `repo test-file 🔁️replica/🧪️tests/🟦️.ts`: 75 pass, 0 fail (116.8 s), including the new reconcile test. A first version of the rule (mtime only) failed the two existing fixtures above; I narrowed it to a byte-equality check.
- `🗂️workspaces/🦀️cargo/🧪️tests/🟦️.ts` (my member-name test) has not been run: both attempts failed before any test with `Cannot find module './⚛️replace/🟦️.ts'` from `📦️artifacts/📤️publication/🟦️.ts` in the source snapshot (the fleet status alert says the `⚛️replace` directory "exists in the live tree but not in the snapshot"). That is a peer's snapshot fault, not this change.
- Not verified: the Rust edits, and any behaviour on m06/m17/m13 (old daemon code, remote disks).

---

# Part 3: why the new daemon refuses to boot on m06, m13 and m17

## Finding: not a local event. The workers' trees mix new code with the old journal schema
- No refusal record names an event: `refused.json` of m06 and m17 says only "self-check exited with 1: the daemon does not boot: Closed fleet event required:  must match exactly one oneOf branch" (m06 last at 15:53Z). m13's last refusal is a different, older one (`tables.dirs.markLive is not a function`, 12-03).
- The message has no event description. The current journal code (`📒️journal/🟦️.ts` `requireEventV1`) always prints `(hlc=... operation=... path=... fields=...)` first (prov-n's change). The code on m06 and m17 therefore predates that change: their tree is stale.
- The self-check does not read any local event. `smokeBootV1` (`🔁️replica/🧮️operations/🟦️.ts`) seeds three files into a scratch worktree and store, and the daemon's own publisher validates the events it writes against the schema file of that tree. The dry-open of the real local state is a separate check ("local state cannot be opened"), which did not fail on m06 or m17. The own-journal tail, the quarantine files, the checkpoint and `lost/` are not event-validated at boot (the quarantine reader catches malformed lines).
- Reproduced exactly: a `put` carrying `kind:"file"` (what the current publisher writes) validated against the HEAD version of `📒️journal/🧬️schema/🔣️.json` (87 lines older, no `kind`) gives " must match exactly one oneOf branch" (empty path); against the current schema it gives no errors (`🗑️generated/worker-v/oldschema.ts`).
- Why the tree is mixed: the daemon code files reached those machines before the stall, the schema file did not. Their follow stopped at the first `kind` event of every origin (Part 2, finding 3), so the schema update that sits behind that point never arrived. The current live code passes: `bun 🔁️replica/📜️script.ts self-check` here gives "66 modules load, 42 schemas compile" (11 s, no skipped check).
- So the premise "a malformed unpublished local event blocks boot" does not hold, and I added no discard-to-`lost/` path: there is no such input to discard, and inventing one would be a shim. The refusal is the safe behaviour: the old daemon keeps running on the code it can start.

## What each worker needs to recover (all need a step on the machine; nothing remote can reach them)
Why nothing remote works: `fleet run --on` needs `replica.ready`; `fleet collect --what=implementation` was refused by m06 and m17 ("not a class this worker collects", old sidecar); the old daemon refuses the `kind` lines, so replication cannot heal the tree itself.

Common recovery (this is the documented bootstrap flow, README "Bootstrap" steps 1-5; `adopt` never lets a fleet-deleted file come back and never overwrites newer fleet work):
1. Stop the replica service of the machine (so the stale daemon does not publish).
2. Get the current fleet module from a good tree: extract the group server's bootstrap archive (the relay writes it, `repo ./📜️script.ts bootstrap-archive` on the server) into a fresh worktree directory, or refresh `🤝️shared-worktree` and its journal schema by copying them from the server tree.
3. `bootstrap-settle`, then `join --adopt` (`--dry-run` first) from that fresh tree, pointing at the old worktree via `relocate` (the provision script does this itself when the installed service points to another worktree, `--relocate-from <old tree>`).
4. Start the service. The self-check now passes (as on this machine), the daemon follows past the `kind` events, `fleet status` loses the "events behind" warning, and the stale launcher tree is deleted by the applied deletes (or by the Part 2 reconcile rule if it reappears untouched).

Per worker:
- g1-m17: tree mixed (new code, journal schema before `kind`), follow stopped at the first `kind` event, 38 992 events behind, 4951 modified paths in its view. Needs the common recovery. Its old `🚪️launcher` tree disappears with the applied deletes.
- g1-m06: same state (39 970 events behind, same refusal, latest 15:53Z). Needs the common recovery. Its `native` failure (Part 1) is independent and fixed in code that reaches it with the same refresh.
- g1-m13: the oldest case. Its cursors stand at segment 101 of m03 (387 391 events behind) and its last two refusals date from 12-03 (a `markLive` mismatch, i.e. a tree older than the code). It also needs the common recovery, and in addition has to come online first (the fleet reports it offline).

## Verification part 3
- `bun 🔁️replica/📜️script.ts self-check --boot-seconds 120` on the live tree: ok (exit 0).
- Old versus current schema check as above. No source changed in this part, so there is no new test; the Part 2 reconcile test and the 75 passing replica tests cover the code that lets such a tree converge once it is refreshed.

# Part 4: the "needs newer code" deadlock, closed in code (A recovery, B publisher gate)

## B. Prevent the cause: `kind` is gated behind an advertised protocol
- New module `🤝️shared-worktree/🔁️replica/📶️protocol/🟦️.ts`. `REPLICA_PROTOCOL_V1=2` means "reads `kind` on puts and deletes". Every replica writes `origins/<id>/protocol.json` (`{version:1,protocol:2}`, temporary name + rename, only when it differs). Old readers ignore unknown files in an origin folder, which a new field in the closed `attest.json` or the closed event shape would not be.
- `fleetProtocolV1` takes the lowest protocol over all live origins (an origin counts when its `attest.json` is younger than 7 days; no `protocol.json` means protocol 1). `fleetReadsKindV1` caches that answer for 30 s per store and origin.
- `publishOnceV1` (`🔁️replica/🟦️.ts`) calls it once per round. Below protocol 2 the put carries no `kind` and the delete carries no `kind`/`executable`/`target`; both are valid shapes of the existing closed schema (put size 8, delete size 5), so no schema change, no compatibility layer. Once every live origin advertises protocol 2, `kind` flows exactly as before.
- Consequence for rollout: new code can be sealed and published at any time; events stay readable by the old fleet until the last live origin has booted new code and advertised. m06, m13 and m17 do not advertise until they run new code, so they hold `kind` back for the whole fleet until the recovery below (or until their attestation is 7 days old).
- Test: `🔁️replica/🧪️tests/🟦️.ts`, "the closed kind field is published only when every live origin advertises protocol 2 ..." (an elder origin without `protocol.json` keeps `kind` out of the segment, an advertising one lets it in, a retired attestation stops counting).

## A. Automatic recovery on "needs newer code"
- New module `🤝️shared-worktree/🔁️replica/🆕️newer-code/🟦️.ts`.
  - `needsNewerCodeV1(message)` recognises the two refusals ("unsupported event version", "Closed fleet event").
  - `recoverNewerCodeV1` runs the steps in order `fetch, validate, apply, settle, dryRun, adopt, restart`, bounded by `NEWER_CODE_BACKOFF_MILLISECONDS_V1` (1 min, 5 min, 30 min; four attempts in all). A failure of any step, in particular of the adopt dry run, stops before `adopt` and `restart`, records `waiting` with the step and error, sleeps, retries. After the last attempt the record says `exhausted` (a new daemon boot starts over).
  - `newerCodeStepsV1` wires the real steps: `fetch` takes the newest code snapshot of the store (`v1/bootstrap/code/<digest>`) whose seal verifies; `validate` verifies it again (nothing written); `apply` copies each differing sealed file through a temporary name and a rename, old bytes to `.cache/f/lost/newer-code-<stamp>/<path>`; `settle` is `settleBootstrapV1`; `dryRun` is `planAdoptV1`; `adopt` is `adoptV1`; `restart` exits with code 75 so the boot stage restarts the daemon in place on the new code.
  - Record: `.cache/f/newer-code.json` in the worktree and `origins/<id>/newer-code.json` in the store (state `recovering|recovered|waiting|exhausted`, attempt, step, reason, error, atMs, nextMs). It is a separate file, not `refused.json`, because the closed refusal schema describes code digests, not recovery runs.
- Wiring: `ingestFollowSlice` in `🔁️replica/🟦️.ts` calls `recoverNewerCode` when a follow error is not a "gone" cursor; once per replica, only for watched daemons (`openWatchedV1` sets the new option `newerCode`), never for one-shot commands or tests.
- Tests: `🆕️newer-code/🧪️tests/🟦️.ts` (5): detection, step order and records, retry after a failing dry run without adopt or restart in the failed attempt, bounded attempts ending in `exhausted` with no restart, record written locally and to the store.
- Limits, stated plainly: the real `fetch`/`apply` steps against an actual sealed snapshot and the exit-75 restart are not covered by a test (no sealed-snapshot fixture builder is cheap here); the orchestration and the gate are. The snapshot only exists in the store after the server's code publication (ten healthy minutes after a new digest), so the automatic path needs a server whose published code can read the `kind` events: until that digest is sealed, the recovery fails at `fetch` and records `waiting`.

## Files changed in part 4
- `🤝️shared-worktree/🔁️replica/📶️protocol/🟦️.ts` (new), `🤝️shared-worktree/🔁️replica/🆕️newer-code/🟦️.ts` (new), `🤝️shared-worktree/🔁️replica/🆕️newer-code/🧪️tests/🟦️.ts` (new)
- `🤝️shared-worktree/🔁️replica/🟦️.ts` (gate in `publishOnceV1`, `newerCode` option and setting, `recoverNewerCode`, call at the follow error site)
- `🤝️shared-worktree/🔁️replica/🧪️tests/🟦️.ts` (gate test, import)

## Verification part 4 (`SEMIO_LANGUAGE=en repo test-file`, foreground waits)
- replica suite: 76 pass, 0 fail (twice: with the gate only, then with the follow-site wiring). Newer-code suite: 5 pass, 0 fail.
- Not run: the Rust crates (still no `repo cargo` ingress) and the workspace member-name test (snapshot fault, part 1).

## Copy-paste recovery for m06, m13 and m17 (once per machine; they run old code and cannot recover themselves)
Run on each of the three Macs as an admin user. Nothing here deletes data: replaced files keep their old bytes under `.cache/f/lost/`, and `join --adopt` never brings back a file the fleet deleted nor overwrites newer fleet work. `GROUP=g1`, `ORIGIN` is `g1-m06`, `g1-m13` or `g1-m17` (check with `cat "$WT/.cache/f/machine.json"`).
```sh
WT="$HOME/Documents/semio"; cd "$WT"
ORIGIN=$(sed -n 's/.*"originId":"\([^"]*\)".*/\1/p' .cache/f/machine.json); GROUP=g1
STORE=$(sed -n 's/.*"storeRoot":"\([^"]*\)".*/\1/p' .cache/f/machine.json)
# 1. stop the stale replica daemon (labels from: launchctl list | grep -i replica)
for label in $(launchctl list | awk '/replica/{print $3}'); do launchctl bootout "gui/$(id -u)/$label" 2>/dev/null || sudo launchctl bootout "system/$label"; done
# 2. take the sealed fleet code of the group server (newest verified snapshot; old bytes are kept)
SNAP=$(ls -td "$STORE"/v1/bootstrap/code/*/ | head -1); STAMP=$(date -u +%Y%m%d%H%M%S)
( cd "${SNAP}files" && find . -type f ) | while read -r f; do
  f=${f#./}; if [ -e "$WT/$f" ] && ! cmp -s "${SNAP}files/$f" "$WT/$f"; then mkdir -p "$WT/.cache/f/lost/newer-code-$STAMP/$(dirname "$f")"; cp -p "$WT/$f" "$WT/.cache/f/lost/newer-code-$STAMP/$f"; fi
  mkdir -p "$WT/$(dirname "$f")"; cp -p "${SNAP}files/$f" "$WT/$f.new" && mv "$WT/$f.new" "$WT/$f"
done
# 3. settle the bootstrap names, dry run the adoption, adopt
R="repo $WT/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/📜️script.ts"
$R bootstrap-settle --store "$STORE"
$R join --adopt --dry-run --group "$GROUP" --origin "$ORIGIN" --store "$STORE"
$R join --adopt --group "$GROUP" --origin "$ORIGIN" --store "$STORE"
# 4. start the service again and check
for label in $(launchctl list | awk '/replica/{print $3}'); do :; done
sudo launchctl kickstart -k "system/$(basename /Library/LaunchDaemons/*replica*.plist .plist)" 2>/dev/null || launchctl kickstart -k "gui/$(id -u)/$(basename ~/Library/LaunchAgents/*replica*.plist .plist)"
repo "$WT/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/📜️script.ts" status --section replica
```
- If the machine's worktree is not the canonical path (m13 in particular), use the provision script instead, which does steps 1 to 4 itself including the relocation: `sudo bash "$SNAP/files/<path of 🐚️.sh>" g1 <origin> --user <account> --relocate-from <old worktree> --plan` first, then without `--plan`.
- m13 additionally has to be online first (the fleet reports it offline); the recovery cannot start before its service runs.
- Caveat on steps 1 and 4: the launchd label names and the service domain (system or gui) are read from the machine, not assumed, but I could not execute this sequence on those machines from here; if a label glob matches nothing, use the label the provision script printed when the machine joined (`launchctl list | grep -i semio`).
- After this, the three machines boot on code with the protocol gate and the recovery, advertise protocol 2, and the next schema change of this kind no longer needs hands.

# Part 5: Rust retention edit and the workspace member-name test (after the reinstall)
- Workspace member-name test: `repo test-file` on `📚️library/🗂️workspaces/🦀️cargo/🧪️tests/🟦️.ts` now runs (the snapshot fault is fixed): 20 pass, 0 fail, including "a member without a package name and a name claimed twice are refused apart, and the duplicate names both manifests". Nothing needed fixing.
- Rust: `repo cargo --store=shared --configuration=prototype -- test -p semio-framework-repo-cargo-base` compiles `semio-framework-repo-cargo-base` with my edits (no errors) and runs 3 unit tests: 2 pass; `the_lane_inputs_of_a_bound_and_an_explicit_manifest_request_are_the_same` fails with `Option::unwrap()` on `None` at `🛤️native/🧪️tests/🦀️.rs:32`, reading the fixture `🏗️build/⌨️command/🦀️cargo/🎯️package-manifest/🧪️tests/🔣️.json` (a row without `args`/`expected`). It does not touch the retention code or my files; I left it for the owner of that fixture.
- Not yet verified: my Rust test `a_touched_receipt_is_still_the_receipt_and_a_replaced_one_names_what_differs` and the `Identity` change live in the crate `semio-framework-repo-cargo-lanes` (`🛤️native/🛤️lanes`). `repo cargo ... -- test -p semio-framework-repo-cargo-lanes` was queued behind the memory ledger for over 27 minutes ("not enough free memory", fleet load 25-70) and had not started compiling when I wrote this; the job is still queued in the background. Run it when the fleet is quieter: `SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test -p semio-framework-repo-cargo-lanes`.

# Part 6: the failing lane-input test and the lanes crate
- Cause: not a malformed row. The test read `🏗️build/⌨️command/🦀️cargo/🎯️package-manifest/🧪️tests/🔣️.json` as a corpus of `cases` with `args`/`expected`, but that fixture now holds `trees` and `outside` (the package-manifest owner tests); there is no `cases` key at all, so `fixture["cases"].as_array().unwrap()` panicked. No fixture with `cases`/`args`/`expected` exists anywhere under `🦀️cargo`, and no TS twin reads one (the TS files that mention `package-manifest` read the trees fixture). The test was a stale remnant of a removed bound-manifest feature.
- Fix (`🛤️native/🧪️tests/🦀️.rs`): the test now reads the live request corpus `📥️request/🧪️tests/🔣️.json` (`arguments` rows: `argv`, `request`) and asserts for every admitted row that `focus` and `profile_of` of the raw cargo tail (the words after the first `--` of `argv`) equal those of the bound `request.cargo`. No `unwrap` on fixture shape: a row without `name`, a missing or non-list `argv`/`request.cargo` or a non-string word panics with a message naming the row and the key; an empty corpus fails with "no admitted row ... was checked".
- Verification: `repo cargo --store=shared --configuration=prototype -- test -p semio-framework-repo-cargo-base`: 3 passed, 0 failed (including this test).
- Lanes crate (queued about 50 minutes behind the memory ledger): `-- test -p semio-framework-repo-cargo-lanes`: 26 passed, 0 failed, 2 ignored; `a_touched_receipt_is_still_the_receipt_and_a_replaced_one_names_what_differs ... ok`. The Rust retention edit is now compiled and tested.
