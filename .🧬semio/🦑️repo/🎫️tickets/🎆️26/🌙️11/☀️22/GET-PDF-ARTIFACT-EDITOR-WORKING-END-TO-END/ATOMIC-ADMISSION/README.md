# 🧩️ Atomic admission of a whole authored edit (2026-12-23)

Four patches, none applied to the live tree. They land **only after the first launch, together with a hub, host and plugin rebuild, and only after a real two-user run**. **No Rust was compiled, formatted or run.** TypeScript was run with bun and vitest on copies, not typechecked. No hub, app or remote machine was touched.

## 1. The finding, checked

"Inserting an image into a hub document is rolled back" is **confirmed by reading; the reasons were partly wrong**.

| Claim | Verdict | Where (current tree) |
| --- | --- | --- |
| Requirement | a transaction tool ending `#original-media` | `replication/…/🔗️causal/🧩️atomic-group.rs:22` |
| Who mints it | only `admit_original_media_batch_with_pages`, taken when the typed operation is a picked, dropped or pasted file's publication | `🏪️store/⚙️engine/…/🖱️store-cursor-operations/🦀️.rs:267`, `🔌️plugin/…/📬️typed-operation-unit/🦀️.rs:496-505` |
| Guest builds no carrier | true: the writer emits an ordinary batch, capped at 262,144 B; nothing writes the prefix `0x80 0 'G' 0` | `🏪️store/🧵️operation-wire/📤️edit/🦀️.rs`, `🧳️custody/🦀️.rs:47` |
| Hub refuses the ordinary batch | true | `🛢️db/🗿️artifact/🧬️contract/…/🦀️.rs:53`, again `⚙️engine/🚦️engine-submit-pipeline/🦀️.rs:124` |
| Hub refuses carrier parts | true: closes `4401 invalid-atomic-document-packet` | `🌎️hub/…/🔌️document-socket/🦀️.rs:39, 785-792` |
| User sees | worker drops the batch, `commandOutcome` rejected `hub.refused`; a mounted browser actor reloads from the hub, a window instance gets inverse rows | `👷️worker/🧮️hub-ack/🟦️.ts` (worker run in `IMAGE-SIZE-LIMIT/SYNC-FINDING`; hub side read) |
| "No code builds the carrier" | **too broad**. Sender, port transport, peer receiver, worker relay, hub ingress, WAL grouping, hello replay and Check In replay exist. Missing: the writer's prefix and the gate | `🔗️backbone/🧩️atomic-transport.rs`, `📦️atomic-hub-group`, `🏪️atomic-hub.rs` |

Found on the way (each shown failing on a copy):

1. The TypeScript assembler split the tool at the **first** `#`, Rust at the last. Every surface app id is `{coordinate}#{role}`, so the worker refused every real carrier (`🧩️atomic-group/🟦️.ts`, `indexOf`).
2. The worker threw on a part while the link was down or before a lease: the edit was lost.
3. A queued carrier was sent **ahead of** ordinary edits authored before it.
4. The worker's 1 MiB retained ledger cannot hold a 512 KiB PNG.
5. Native, wasm, MCP and wgpu sync had **no** carrier support either way; enabling the gate alone would break them.
6. Rolling back a large edit on a hub document built one message above the 262,144 B port limit.

### Every kind of edit affected, by plugin (read, not run)

| Plugin | Edit | State |
| --- | --- | --- |
| stdio (PDF) | insert image on a page (picker, drop, paste; PNG and JPEG) | affected: hub documents only |
| draw | import image (picked file) | affected the same way |
| layout | import image | picked path looks broken **before** sync, on every document: its wire has no original message admission and it emits unpaged mutations. Not fixed here |
| norm (DIN 16798) | hourly source file | pages emitted, but no original message admission: same suspicion. Not fixed |
| cad | import CAD file | child edits, another path; never carries this tool |
| all others | — | no original-media picker found; ordinary edits, undo, redo and typing are not affected |

## 2. Why admission is off

**Unfinished, not a recorded defect or limit.** `ATOMIC_SOCKET_PERSISTENCE_ENABLED` was `false` in the commit that introduced it (`b4927d2c311c`, 2026-11-21) and has never been `true`.

- `26/09/28/FEATURE-COMPLETE-PDF-ARTIFACT-EDITOR/raw-atomic-hub-and-scheduler.md`: "The Hub feature remains disabled. Full native DB commit/restart and a two-client mounted acceptance run remain unverified." Its guest writer stage (`raw-store-atomic-stage.py`, the prefix) never landed; patch 4 is that hunk.
- I replaced the switch with an enforced scope (below).

### Note 2026-12-23: why the audit's concern stays covered

`26/09/16/LAYOUT-PLUGIN-END-TO-END/HUB-ATOMIC-GROUP-AUTHORITY.md` (not edited) recommends keeping the route closed until child-member authority exists, and calls the single-artifact guarantees sound. Patch 1 opens only that single-artifact half, and may land only as long as all of this holds:

- **Enforced scope** (`atomic_scope_refusal`, schema `🔌️document-socket/🧬️schema/🧩️atomic-admission/🔣️.json`): every row's document is the socket's, its actor the socket's, its diff **and** inverse schema the document descriptor's `artifact_schema`, one non-empty original-media transaction, each operation id once.
- A row naming another document (a child or member), a child or member schema, a path map row or a history row is refused **before any write and before `admit_writes`**, with its own code: `atomic.scope.foreign-artifact`, `foreign-actor`, `foreign-schema`, `mixed-transaction`, `duplicate-operation`.
- The socket issues no member capability and never calls the member-commit owner.

Limit of the claim: the hub does not read payloads. A row of the document's own schema whose payload *mentions* a child id is accepted, exactly as the ordinary `Commands` route accepts it; it writes this document's log only and creates, commits or authorizes nothing about that artifact. Anyone extending the route to parent-and-child groups needs the audit's items 1-3 first.

### The audit's test list, for one document

| Item 4 case | Law (`…/🔬️unit/🧩️atomic-admission-laws/🦀️.rs`, real hub socket) |
| --- | --- |
| foreign actor, document, child row (and the other scope cases) | `every_row_outside_the_socket_scope_is_refused_by_name_before_any_write` |
| revoked between pages | `a_session_revoked_between_parts_commits_nothing` |
| revoked after assembly, before submit | `a_session_revoked_after_the_last_part_and_before_submit_commits_nothing` |
| exact replay vs changed payload, same ids | `an_exact_resend_is_acknowledged_and_a_changed_payload_…_is_refused` |
| failed durable write (never accepted) | `a_failed_durable_write_is_never_answered_as_accepted` |
| reconnect, grouped replay | `a_connection_lost_between_parts_…_arrives_whole` |
| happy path, two sockets | `a_whole_edit_commits_once_and_reaches_a_second_socket_whole` |

Not covered there: a process restart that reopens the store (engine law in the DB test only; the socket law restarts the server over the same state). Foreign tenant is decided at the socket upgrade, not by this route. Stale parent checkpoint, member preparation and crash between decision and member installation have no single-document meaning.

## 3. Design

| Concern | How |
| --- | --- |
| Carrier | existing: `prefix, edit id, rows`; SHA-256, 64 KiB parts, at most 2 MiB, 256 KiB per row |
| Worker | the guest's parts are assembled, then the rows enter the **ordinary outbox** with their edit id. At the head of the queue they are sealed and sent as one batch. Order, offline queueing, resend, settle-by-catch-up, rollback and the pending count are the ordinary ones. The separate atomic queue is deleted |
| Rust sync | one shared `AtomicEditRelay`: assembles guest parts, sends the edit's run as one batch, assembles tag 16 into one `Commands` frame, hands the guest parts again |
| All or nothing | hub commits the group in one WAL transaction after the last part; a refusal answers the one batch id |
| Authorisation | live socket authority on every part (close 4401); the scope rule on the sealed whole; write permission on the sealed whole, before commit |
| Limits | 2 MiB, 32 parts, rows bounded by the carrier decoder, the socket's command budget; an unfinished group closes after 30 s without a part (`atomic-group-deadline`) |
| Retry | the same edit and rows give the same bytes; the engine answers a committed edit with its receipt and does not relay it again |
| Restart between parts | nothing was committed; the author sends the whole edit again |
| Concurrent edits, stale base | the engine's ordinary conflict policy over the whole group; a refused group leaves nothing |
| Delivery, late joiners | fanout, hello tail and catch-up keep the group whole (existing); Check In replay too (existing) |
| General | keyed on the tool rule, not on PDF or images. An ordinary edit larger than one batch still has no carrier |

Ledger: carriers are counted apart, so the ordinary 1 MiB bound is unchanged.

## 4. With content by digest

| Part | Once events carry only a digest |
| --- | --- |
| Hub group admission, WAL descriptor, grouped replay | stays: it is what makes a multi-row edit one unit. The outbox otherwise cuts at 16 rows or 128 KiB |
| Carrier parts above 64 KiB, raised ledger | still valid, but a picked image edit is then one small part |
| PDF's 32 KiB hex parts, the 2 MiB bound as an image limit | go (`CONTENT-BY-DIGEST.md`) |
| Content bytes | travel by the blob routes, **never** through this carrier: build no paging or resume here |

`CONTENT-BY-DIGEST.md` suggests minting an ordinary transaction for picked images instead. With this landed that is not needed.

## 5. What now works, and what does not

| Image | After landing |
| --- | --- |
| PNG up to the declared 512 KiB | one edit, about 1.05 MiB carrier in 17 parts |
| JPEG up to roughly the 256 KiB row bound | one edit (the exact encoded size of the single row was not measured) |
| JPEG above that | still refused **before** commit, on every document: the writer puts the whole file in one row. Needs content by digest (or parts in the PDF writer) |

### Can a plugin receive a second part before it finished the first?

**Yes** (read in both hosts, not run). The React actor path serialises deliveries and drives wake turns while the guest reports more work, and the MCP gateway drives to idle, but the wgpu native host settles a turn only until it goes quiet or a deadline passes (`kernel-pool/🔄️exchange-and-turn-settling`), and the wgpu browser door was not shown to do more.

- On the **live** tree the second part faults ("still owns a prior delivery").
- `IMPORT-SAFETY/import-safety.patch`, earlier in the landing order, already fixes the order problem: a waiting part queues in the port behind the others and is taken one at a time (`push_inbound_atomic`, `take_inbound_atomic`). **Patch 4 depends on it.**
- What was still wrong: that queue was bounded by the ordinary 1 MiB, less than a 512 KiB PNG's carrier (about 1.05 MiB). Patch 4 gives carrier parts their own bound, 2 MiB + 64 KiB, within the 64-message limit; law `🔗️backbone/🧪️waiting-carrier/🦀️.rs`.
- A part out of order is refused by the receiver as before.

### Old hub, new plugin

An old hub closes `4401 invalid-atomic-document-packet` on the first part. Before: resend, close, resend, for ever. Now the edit is taken back once with the closed code `local.hub-outdated` ("Change not applied: this hub cannot take a change this large. It needs an update." / German), and nothing is sent again.

- TypeScript worker and native Rust: decided by the close reason, at the first close.
- wasm Rust: its socket door passes only the code, which also ends sessions, so it takes the edit back after the **second** 4401 close with a whole edit in flight.
- Law: the last case of `🧪️tests/📨️document-backbone-batches` (failed before the fix, passes after). The Rust paths have no test.

## 6. Files

| Patch | Files | Content |
| --- | --- | --- |
| `1-hub-admission.patch` | 12 | framing and scope rule in the replication crate; hub socket: scope instead of switch, part deadline, refusal ack, explicit 4401; schema, fixtures, Ajv law, socket laws (the laws crate gains `db_storage` with `testkit`, so `Cargo.lock` changes); DB resend law |
| `2-browser-worker.patch` | 25 | the six fixes above; `🧮️atomic-custody`; `local.hub-outdated` (contract, schema, fixtures, English and German); `admission.test.ts`; `ack.test.ts`/`ack.json` removed with the function they tested |
| `3-rust-sync.patch` | 15 | `🧩️atomic-relay`; native and wasm actors; outdated-hub handling; wgpu notice |
| `4-guest-carrier.patch` | 4 | the writer's prefix, the switch, its test; the port's carrier bound and its law |

Crate limits (counted roughly, not by the repo check): `document-routes` was 3,090 of 4,000 lines and gains about 40; `store-sync` gains about 200; `store-sync-native` was at 204,799 of 262,144 bytes after `rust-delivery` and gains a few thousand; the hostile-input laws crate goes to about 2,050 lines, 170 KB, 8 files. `replication-history`, `reactor-turn`, `document-media` and `decl-surface` are not touched.

`carrier-oracle.py` computes the carrier fixture with a separate encoder (stdlib `hashlib`).

## 7. Landing position

**After the first launch**, after the whole prepared order (`LANDING-ALL/rehearse.py` `ORDER`, then `IMAGE-DROP-PASTE` and `IMAGE-SIZE-LIMIT`). Order 1, 2, 3, 4; `git apply` from the repository root. Checked on copies: the touched files with the earlier patches that change them, then these four: all apply and reproduce the edited files. The whole-tree rehearsal was not run.

**All four together, with hub, hosts and plugins rebuilt**, and released only after a real two-user run (hub document, two people, a 100 KiB and a 300 KiB image, one reload, one hub restart) in the React and the wgpu shell.

## 8. Commands, smallest first

TypeScript (run on copies, results in brackets):

1. `bun test` `🌎️hub/🧪️tests/🧩️atomic-admission/🟦️.test.ts` [1 pass]
2. `bun test` `…/👷️worker/📦️atomic-hub-group/🧪️tests/admission.test.ts` [14 pass before the follow-up; 13 failed, 1 pass on the unchanged worker]
3. `bun test` `…/🧩️atomic-group/🧪️tests/member-scope.test.ts`, `…/🧪️tests/📬️remote-delivery/🪟️unconfirmed/🟦️.ts`, `…/🧪️tests/🚪️hub-socket-close/🟦️.ts` [1, 6, 4 pass before the follow-up]
4. vitest `-c …/💻️os/🧪️tests/🎚️config/🟦️.ts worker-law` [104 pass]; the whole project [the same 10 failures and 1 failing file before and after]
5. vitest, React renderer config, `ShellHelpers/🧪️tests/🧪️command-rejection`, level `long` [3 pass]
6. `ts-typecheck` [not run]

Rust (**none compiled or run**; `$T` = ticket folder, after the launch build):

```sh
CARGO_GATE_PRIORITY=5 sh "$T/cargo-gate.sh" atomic-wire test --lib --no-fail-fast --manifest-path Cargo.toml -p semio-framework-replication-causal -p semio-os-store-operation-wire -p semio-os-kernel-store-backbone
CARGO_GATE_PRIORITY=5 sh "$T/cargo-gate.sh" atomic-sync test --lib --no-fail-fast --manifest-path Cargo.toml -p semio-os-store-sync -p semio-os-store-sync-native -p semio-os-store-sync-tests-1
CARGO_GATE_PRIORITY=5 sh "$T/cargo-gate.sh" atomic-db test --lib --no-fail-fast --manifest-path Cargo.toml -p semio-os-kernel-db-artifact-engine original_group
CARGO_GATE_PRIORITY=5 sh "$T/cargo-gate.sh" atomic-laws test --no-fail-fast --manifest-path Cargo.toml -p semio-hub-hostile-input-laws atomic_admission_laws
CARGO_GATE_PRIORITY=5 sh "$T/cargo-gate.sh" atomic-hub test --no-fail-fast --manifest-path Cargo.toml -p semio-hub-route-models -p semio-hub-document-routes
CARGO_GATE_PRIORITY=5 sh "$T/cargo-gate.sh" atomic-wasm check --manifest-path Cargo.toml --target wasm32-unknown-unknown -p semio-os-store-sync-wasm
```

Package names were not checked against the manifests. Then plugins (stdio-pdf, draw) and the two-user run.

## 9. Risks and what is unproven

- **All Rust**, including every socket law. Compile errors are possible anywhere. The guest writer's funded steps with the prefix were never executed.
- The wgpu host may stop settling while parts still wait; they are then folded on a later turn, so a peer's image could appear only after the next event.
- Waiting carrier bytes count toward the import backlog guard: a peer's large image arriving during a local file import cancels that import ("import the file again").
- Two peers' largest carriers waiting at once exceed the port bound and fail that delivery.
- The guest's actor must equal what the hub path expects: hosts rewrite it when sealing, so the author's own echo is dropped by mutation id. Not run against a real guest.
- The part deadline and role refusal of the hub have no law. The TypeScript "hub" is a test double.
- WAL, hello tail and fanout with 1 MiB groups were never measured.
- The grouped engine branch skips `db_projection` for its rows; whether any live query needs them was not examined.
- Preparing a 2 MiB carrier in funded guest turns may be slow, with no progress shown beyond the import job's.
- A role without write permission can make the hub buffer up to 2 MiB before it is refused.

## 10. Separate finding: picked files in Layout and DIN 16798 (not fixed; read, not run)

Both fail in the plugin, before any sync, on **every** document (folder, tab, hub).

| Where | What |
| --- | --- |
| `✏️s/🔌️plugins/📏️layout/…/✳️any/✏️editor/🎞️reserved-import-job/⚙️work/🦀️.rs:256` | the picked image completes with `Emit { artifact_mutations: mutations, .. }`, not paged |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/…/✳️any/✏️editor/hourly-source-work.rs:88` | emits `artifact_mutation_pages`, but the norm plugin never registers `with_original_edit_message` |
| `🧰️framework/…/🔌️plugin/…/📬️typed-operation-unit/🦀️.rs:498-499` | a picker's publication must have empty `artifact_mutations` ("Original picker requires one internally qualified paged edit"): Layout stops here |
| `🧰️framework/…/🏪️store/⚙️engine/…/🖱️store-cursor-operations/🦀️.rs:299` | original media needs a registered actor, pages and causal issuer; without `with_original_edit_message` it refuses: DIN 16798 stops here, and Layout would next |

PDF and draw register the issuer and page their edit. A fix is that registration in both plugins and paged emission in Layout, with a picked-file test each.
