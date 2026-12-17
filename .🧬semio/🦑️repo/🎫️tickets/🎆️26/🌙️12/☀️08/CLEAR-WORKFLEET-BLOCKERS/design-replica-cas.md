# Design: compare-and-swap writes, version journal, ancestry (flight 89, lane WRV)

Status: design only, nothing applied. Test-first work starts after the open flight-88 parts are green. Greenfield cut: no migration, no legacy path, no flag. Twins: TS and Rust. Schema first.

## 1. What the tree already does (read from the code, 15 Dec)
- Every `put` of the journal schema (`📒️journal/🧬️schema/🔣️.json`, `PutEvent`) carries `base`: the sha256 the author's own register held when it wrote (`null` for a create). `reassert: true` marks an explicit republish or restore.
- A receiver holds a put whose base is not the head on a ring (`ring_holds`, flight 87), a row adopted without a disk match is `unverified` and the only row that publishes without a base, and an apply leaves an echo stamp so a fresh local write is told from an echo.
- `staleRepublishV1` (`🔁️replica/⚖️clash/🟦️.ts`) names a put stale when it leaves content that an earlier event left, differs from its predecessor and was not written on top of it. It is decided at fold time from the events only, but it catches only a re-put of OLD BYTES; a stale peer's edit with new bytes falls through to last-writer-wins by HLC.
- Lost edits are written to `conflicts.json` (`📣️conflicts`) and `.cache/f/lost`; deletes are undoable (`↩️undo`, trash blobs 24 h). There is no undo for an overwrite, and attest and doctor do not show conflicts.

## 2. Why 180 files still reverted (to be proved against the store before the cut, step 0 of the plan)
1. HLC is `max(wall, seen)`: a stale peer's fresh HLC outranks the head, so LWW lets it win. Ancestry never enters the fold except for the narrow stale rule above.
2. The hold of flight 87 is a per-machine, temporary state; a machine that restarts or compacts loses it, and the other machines fold the revert as the winner.
3. Nothing keeps the overwritten version: after a compaction the old event is gone, after 24 h the blob is gone, so the revert cannot be undone by a verb.
Step 0 (read-only, uses `fv-revert-144.py`, `fv-stale-heads.py`, the segments of the three stale peers): for each of the reverted files classify the put as (a) re-put of old bytes with a base that is not the head, (b) unverified row without base, (c) edit of new bytes on a stale base, (d) other. The cut below covers (a)-(c); (d) is reported and not designed for.

## 3. Rule: admission by compare-and-swap, decided in the fold
The fold takes the events of a path in HLC order (total order, already so). For each event it keeps `head` (content of the last ADMITTED event, `null` when absent or deleted) and a `chain` (the last 16 admitted contents, newest first):
- `put` or `delete` with `base == head` -> admitted: head becomes its content.
- `base != head` and `base` is in `chain` (written on an older version: stale) -> REFUSED: it does not change the head, the fold records a `Conflict{kind:"stale-base"}`.
- `base != head` and `base` not in `chain` (unknown ancestry, e.g. a machine offline longer than 16 versions) -> REFUSED as `Conflict{kind:"foreign-base"}`.
- `base == null` with `head != null` and not a create of an absent path -> REFUSED (blind create over live content), except `reassert: true` whose base names the head it restores: admitted when base == head.
- A `delete` carries the base of the content it deletes and is refused the same way (a stale peer cannot resurrect or delete newer work).
- Same content as head: admitted without change (idempotent).
Refused events stay in the journal (immutable, byte-identical); only the fold ignores them. The rule is a pure function of the ordered events, so every machine that holds the same events decides alike. A late event with an earlier HLC re-folds the path from its snapshot row (same cost as today's LWW insert); the snapshot row stores `head`, `chain` and the refused set of the path so the re-fold needs no history older than the snapshot.

The AUTHOR executes the consequence, the others only fold: a machine whose put was refused sees it in its fold, takes the head to disk and rebases its bytes: three-way merge of (base, head, mine) with the existing `🔀️merge` (a clean merge is published as a new put on `base = head`; a conflicting one keeps the head, stores mine in `lost/` and the version journal and records `Conflict{kind:"merge-conflict"}`). A machine never rewrites a peer's file because of someone else's refusal.

`ring_holds` becomes the early, local form of the same rule (hold until the fold decides) and keeps its tests; the fold is the permanent form.

## 4. Ancestry on the receiving disk (no timestamps)
The materialiser decides to overwrite a local file by content ancestry, not by HLC against mtime: local sha == head's predecessor or a chain member -> safe to overwrite; local sha not in the chain -> an unpublished local edit: keep it (publish with `base = chain-known head` through the author path above, or `lost/` when it cannot merge). The echo stamp of flight 87 stays only as the cheap pre-filter for "this write is my own apply".

## 5. Version journal
- Compaction no longer drops the events it retires without a trace: for every path it writes the retired content events (hlc, origin, sha256, base, verdict, bytes) to `v1/versions/<shard>/<path-key>.jsonl` (append-only, newest last), bounded per path by `versionsPerPath` (32) and `versionDays` (30), the blobs stay referenced so `reclaim` keeps them while a journal row names them. In the hot window the segments themselves are the journal; the verbs read both.
- Verbs (`repo fleet ...`, one tool-independent catalogue entry each, schema-first, progress and cancel):
  - `versions <path>`: list admitted and refused versions with origin, time, verdict, bytes (en/de).
  - `restore <path> --to <index|sha|hlc>`: publishes a put with `reassert: true`, `base = head` (admitted by the same rule, so a restore never races a newer edit unnoticed).
  - `undo-overwrites --origin <o> --since <hlc|ms> [--dry-run]`: for every path whose head event came from the origin in the window, restore the predecessor; this is the bulk undo of an incident like today's 180 files.
- Retention: `versionDays` 30 and `versionsPerPath` 32 are topology settings (`replica.versions`), the compaction retention rule of flight 88 already names holders that need segments.

## 6. Visibility
- `conflicts.json` records gain `kind` (`stale-base`, `foreign-base`, `merge-conflict`, `lost-edit`), `base`, `head`, and the en/de text; the existing ledger cap stays.
- Attest gains `conflicts`: `{count, last:[{path, kind, origin, wallMs, en, de}]}` (at most 5, newest first, same shape discipline as `faults` of flight 88); the doctor reads it and prints one line per refusal in the user's language; the same rows feed `repo fleet versions`.

## 7. Schema and twins (schema first)
- Journal schema: no field added to `PutEvent`/`DeleteEvent` except `base` required on delete (check: delete may already carry it, `↩️undo` reads `base` of deletes). Fold schema (`📒️journal` and the manifest/snapshot schemas): row gains `chain` (array of up to 16 sha256) and `refused` (count); snapshot and manifest-row format bump (the replica fold format, NOT MEM's host-capacity grant format 10: two unrelated formats, both reader-first; they must not ship in the same flight, see section 10).
- New shared vectors `🔁️replica/⚖️clash/🧪️tests/🧫️fixtures/admission.json` (24 cases): fast-forward, concurrent edits same base, stale re-put of old bytes, stale edit with new bytes, blind create over live content, delete on stale base, restore with reassert, same-content idempotence, base outside the chain, late event with earlier HLC, chain overflow at 17, equal HLC tie by origin. Independent Python oracle plays the same vectors. TS (`⚖️clash`) and Rust (the engine fold, where `stale` is decided on the Rust side; location confirmed in step 1) must produce the same verdicts, head and chain.
- Schemas for the verbs and the version journal row; texts en/de in the `📖️texts` catalogue; docstrings with emoji; no comments in definitions.

## 8. Test-first plan and flights
1. (89a) Vectors, schema, oracle, pure rule in both twins, red first. Step 0 classification posted.
2. (89b) Fold integration: engine (Rust) and replica (TS) refuse by rule; engine test: the incident replayed (a stale peer re-puts old bytes with a fresh HLC, then restarts, then compacts: the head must hold on every peer); two concurrent edits on one base: both survive (one merged or `lost/`), none silently dropped. Materialise by ancestry.
3. (89c) Version journal in compaction plus verbs `versions`, `restore`, `undo-overwrites` with a kill-point test (the existing kill-point harness extended).
4. (89d) Attest `conflicts`, doctor lines, `conflicts.json` kinds, en/de.
Cross-checks: whole daemon crate, engine whole suite, compaction TS/Rust, attest, tiers vectors; one cargo at a time.

## 9. Risks and decisions taken (opinionated, no questions)
- Order dependence is the price of CAS: decided by keeping the rule a pure function of complete ordered events and storing `head/chain` in the snapshot row.
- Offline longer than 16 versions of a path: its put is refused as `foreign-base` and merged by its author; losing bytes is impossible because refusal never deletes, only re-routes to merge or `lost/` plus the version journal.
- `foreign-base` on first contact of a fresh machine is avoided because a joining replica adopts the snapshot (unverified row, no publish before it matches the disk).
- No compatibility layer: old events without the chain fold as admitted-from-empty-chain; the greenfield store is rebuilt from the snapshot of the cut flight.


## 10. Step 0 result (read-only, store of 15 Dec 16:4x; scripts `wrv-scripts/cas-step0.py`, `cas-step0b.py`, `cas-step0c.py`)
Evidence: all retained journal segments (93,802 put/delete events, 76,994 paths, 0 torn lines, compaction has removed older history) and the conflict ledgers `origins/*/conflicts.json` (12,435 records).
1. DOMINANT (proved): concurrent edits resolved by last-writer-wins. The ledgers hold 232 losses on 9 Dec, 1,382 on 10 Dec, 6,748 on 11 Dec, 2,004 on 12 Dec, 184 on 13 Dec, 40 on 14 Dec (none on 15 Dec); the big pairs are `m03` lost to `m11` (997), `m17` to `server` (901), `server` to `m13` (747), `m05` to `m14` (658), `server` to `m15` (539), `m12` to `m15` (448): each is a loser with its own edit on a stale base whose bytes went to `lost/` (retrievable) while the winner's put won by HLC. This is class (c) of section 2 and it is what CAS with author-side merge removes.
2. CAS-REFUSABLE today (retained events of 15 Dec, put with new or old bytes whose base is neither the predecessor nor null): 22 `stale-base` edits (server 18, m07 4), 13 `foreign-base` edits (server 11, m14 2); old bytes with base `null` over live content: 13 (server 11, m03 2). Total 48 events the rule would refuse. Class (a)/(b) of section 2; a re-put of old bytes on a STALE base (the case `staleRepublishV1` was written for) does not occur today: 0.
3. NOT REFUSABLE by CAS (base is the head, so the author had read the head): 269 puts of old bytes today (146 plain, 123 `reassert`), by server (about 190), m03, m14, m20. Samples: lane reverts of the day (09:41, 13:11: server rewrites its own earlier content with base = head), and delete-breaker restores (04:22, 06:59: m07 deletes `*-orig06.ts` files, server reasserts them 2 to 4 s later with base `null` = the head after the delete). These are deliberate under the rules; the remedy for a wrong one is the version journal, not the fold. This is class (d) of section 2.
4. One hole found: `reassert` with a base that is not the head is accepted by receivers as "written on the head it names"; the rule of section 3 closes it (a reassert is admitted only when its base is the head).
5. The journal cannot show the receive side: a receiver that overwrote a newer local edit with an older head leaves no event. Section 4 (ancestry on disk) covers it; evidence for it is only the ledger of item 1.

Order decided from the proof: 89a vectors, schema, oracle, pure rule (small, needed by all) -> 89c version journal and the verbs `versions`, `restore`, `undo-overwrites` (no fold change, no format bump, recovers every class including the 269 deliberate-looking ones and the 12k ledger losses before compaction removes them) -> 89b fold integration plus author-side rebase and materialise by ancestry (the actual prevention of item 1; the format bump) -> 89d attest and doctor conflicts. The format bump of 89b rides in flight 89 only after MEM's grant format 10 landed in flight 88.

## 11. Live evidence 15 Dec (LIV 17:05, SSH 17:37) and its consequence for 89b

Read-only, from `/Users/Shared/semio-store/v1/origins/*/segments` with `wrv-scripts/cas-replay-evidence.py liv|ssh` (sha256 prefixes below).

### 11.1 Classification (both incidents are the same mechanism)

- LIV, six sites (journal and engine faults renderers, journal/daemon/engine Cargo.toml), first revert 17:05:53 by g1-server:
  - `journal/faults/🦀️.rs`: server put `a95946` base `0ed591` (the revert, base == head) at 17:05:53; then g1-m15 (17:05:55), g1-m12 and g1-m14 (17:05:56) each put `0ed591` (LIV's text again), flagged reassert, base `a95946` (== head); only the second revert at 17:07:19 (g1-server, base `0ed591`) stuck.
  - The other five sites show the identical shape (journal Cargo.toml `985369`/`ca4827`, engine Cargo.toml `0b0561`/`8f08de`, engine faults `65b1cd`/`606e66`, daemon Cargo.toml `bb5e85`/`32d740`).
  - The same ping-pong already ran at 16:56:01..16:56:30 (m12, m14, m20 reasserting against the server, three rounds).
- SSH, five fleet-status files (`fleet-status` ts, py oracle, schema, runtime schema, findings rs), revert 17:37:45 by g1-server:
  - g1-m12 (17:37:50), g1-m14 (17:37:51), g1-m15 (17:37:54) each reasserted the OLD bytes with base == the revert's sha (head). The server put the revert again at 17:38:47. The tests ts shows the same (97ef12 reasserted three times, server again at 17:38:04).
  - The "stale copy" is therefore not a slow replica: it is a reassert emitted by three holders against the freshly landed revert.

### 11.2 Why the pure rule of 89a is not enough

- Each reassert has `base == head`, so rule 2 (`base == head` -> admitted) would admit it. A CAS that only compares bases accepts all of these reasserts and the revert is lost exactly as today.
- Root cause is upstream: the revert is a put of old bytes (content in the lineage), so `lineage::stale` / `staleRepublishV1` classifies it as a stale republish; the ring holds it, and holders `reassert_head` the content they believe is the head. The author's base was the head, i.e. an intended overwrite, but the hold treats content age as intent.

### 11.3 Consequences for 89b (ranked first)

1. Admission by ancestry replaces content-age staleness: a put whose base is the head is an intended edit and is never held, whatever its bytes (the 269 lane reverts and delete-breaker restores of section 10 are the same case).
2. The reassert path (`reassert_head`, `reassert`, `reasserted`, `reassert_prior`, the TS twin) is removed, not guarded: no daemon emits content as an author. A put carries `reassert: true` only in old journals; the fold treats any put whose author is not the originator of the base as foreign and refuses it with verdict `echo` (new verdict, added to the 89a schema and both twins with 89b).
3. Holders that disagree with a head converge by fold (head from HLC order among admitted events) and rebase the working file with `🔀️merge`; they never write.

### 11.4 Replay tests for 89b (vectors named, data extracted from the store)

- `replay-liv-journal-faults`: events `[server put 0ed591 base null][server put a95946 base 0ed591][m15 reassert 0ed591 base a95946][m12 reassert 0ed591 base a95946][m14 reassert 0ed591 base a95946][server put a95946 base 0ed591]`; expected head `a95946`; verdicts `admitted, admitted, echo, echo, echo, noop`... (last put re-states the head, but its base is not the head: expected `stale-base`, refused; head stays `a95946`).
- `replay-liv-ping-pong-1656`: 16:56 sequence (server, m12, m14, server, m20, server); expected head after the last server put, one stable head.
- `replay-ssh-fleet-status-tests-ts`: `[server 321d8b base 97ef12][m15,m14,m12 reassert 97ef12 base 321d8b][server 321d8b base 97ef12]`; expected head `321d8b`.
- `replay-ssh-fleet-status-schema`, `-py`, `-runtime-schema`, `-findings-rs`, `-ts`: the same shape (server revert, three reasserts, server again) with the sha pairs listed in the script output.
- Test files: `R/⚖️clash/🧪️tests/🤝️admission.ts` (+ Rust `lineage` unit test over the same fixture rows, Python oracle mode `admission`), real hashes replaced by `h1`..`h3` in the fixture.

### 11.5 Order

89b moves ahead of 89c: 89a (done in drafts, pure rule) -> 89b (echo verdict, remove reassert, ancestry hold-free fold, format bump) -> 89c -> 89d.
