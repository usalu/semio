# 🔌️ The switch as native verbs, and protection from old builds

23 December 2026. Design; nothing here is built yet. Order from the coordinator, checked against the code by reading.

## 1. Native verbs below `repo replica`

| Verb | Does |
|---|---|
| `sync --on [--require-this-protocol] [--without <machine>]` | checks the members (section 3), then removes the off switch of this machine |
| `sync --off --intent deliberate` | writes the off switch first, then asks the daemon |
| `sets release\|withdraw <set>` | as the TypeScript command today |
| `rounds release` | as the TypeScript command today |

- `sync --off` never depends on a daemon. It writes the switch, reads it back, and only then looks for a daemon. Answers: no daemon runs; the daemon stopped (when); the daemon has not answered, what it was last doing, and the latest time it may still write (switch time plus `boundSeconds` of `SyncSwitchPolicy`).
- A switch that cannot be read counts as off.
- Shared cases for Rust and TypeScript, an independent Python oracle, every answer in English and German, outcomes through `repo-outcome`.
- Lines in `🌳️command-tree/🦀️.rs` and `root.json` form a block of their own; existing lines keep their order.

## 2. The bound must hold for everything

- Applying a large file: write to the temporary file in parts and ask the switch between parts. The rename is the only step that changes the shared tree. After "off" the temporary file is removed and the old file stays.
- Rust `code::publish`: ask the switch between files; an unfinished copy stays staging and is never sealed.

## 3. Old builds

An old build knows none of the new rules and ignores `v1/floor.json`. A rule that the old build has to follow does not protect anybody. The new members must be out of its reach.

**A new store root.** Every store path is built from one store root (`<root>/v1/…`). The new build resolves the root to a new folder on the same store volume. An old build resolves the old root from the configuration in its own tree. So it
- cannot publish to the new members: they never read the old root;
- cannot compact, delete or overwrite anything of theirs;
- receives nothing from them: it stays as it was until it gets the new build.

The new store is seeded once from one chosen, checked tree. The old root is not changed or deleted by the switch. A person decides later what happens to it.

**A machine that was away.** With the new build it joins like a new machine with an existing tree: receive-only, its differing files are kept under `.cache/f/lost`, nothing of it is published over the others.

**From then on.** Every member writes the rule number of its build. `floor.json` in the new root names the lowest number allowed. Every build that can reach the new root knows this rule and refuses itself below the floor.

**Refusal of the switch.** `sync --on` lists the machines known from the topology and from both roots. It refuses while one of them has not shown the new build in the new root, and names each with its last sign of life. `--without <machine>` leaves one out by name. That machine is recorded as retired and can come back only by joining.

## To be proven before this counts

1. No direct way between machines goes round the store root: relay, mesh, peers, code sharing, bootstrap. Not checked yet.
2. What an old daemon does with the old root when nobody else writes there. It must not read silence as deletions. Not checked yet.
3. Whether the store root is resolved in one place in both languages. Many files join `"v1"` to a given root; where the root itself comes from has not been traced completely.
4. A case with a real old build's rules against a new store: it publishes, and no new member changes a file.

## Conditions of the coordinator (23 December)

Design accepted, in patches only. **The real store is seeded only when switching on, as a step of its own with the coordinator, after a dry plan.**

1. The four proofs above come first, each as a test with its name listed here.
2. Dry plan of the seeding: source tree, number of files, bytes, digest, and what differs from the last state each member published. Differing files of other members land under `lost/` and are listed per machine. The seeding can be interrupted and repeated; nobody can join a half-seeded root.
3. Space: what the second root needs on the store volume and on each member. The program never deletes the old root.
4. The name of the root comes from one value, the format generation in the schema. No reading of the old format in the new build.
5. `--without <machine>` is an event with who, when and why. The machine is told so when it returns, in English and German.
6. The memory figure for the start is stated again without the old deletion rows. Expiry stays a condition for lasting use.

## Proof 3, traced by reading (23 December, not tested)

The store root has two sources:
- `storeMount.<platform>` of the topology, used when a machine is seeded or joins (Rust `🪪️identity/🦀️.rs:21`, `↩️undo/🦀️.rs:17`; TypeScript `⌨️command/🟦️.ts:212,424,611`, `🥾️bootstrap/🟦️.ts:362`). `storeMount` is also the mount point of the drive (mount units, checks), so it must stay as it is.
- `storeRoot` in `.cache/f/machine.json`, written once at seed or join. The daemon, mesh, conflict verbs, doctor, fleet status, remote cache, dashboard, change journal and build scripts read it directly. `SEMIO_FLEET_STORE_ROOT` overrides it in several of them.

**Trap:** a machine that gets the new build keeps its old `machine.json`, and with it the old root. The new build alone does not move it.

Rules that follow:
- One function per language forms the root: mount point plus the folder of the format generation. Only seed and join call it, and they write the full path into `machine.json`. The other readers stay unchanged.
- `machine.json` carries the generation. The daemon and every writing verb refuse when it is missing or differs from the generation of the build, and say that this machine has to join again. Nothing is read from or written to the old root.
- A path given by `--store` or `SEMIO_FLEET_STORE_ROOT` is checked in the same way through a generation record in the root itself. Without that record nobody writes; seeding writes it last, so a half-seeded root cannot be joined.

Test: a machine with the new build and an old `machine.json` publishes and applies nothing, in either root, and says what to do.

Still to trace for proof 1: relay and its `--peers`, the mesh programs below `<store>/v1/bootstrap`, the self-update of the daemon (`🏃️daemon/🔄️update`), the address sets, code sharing.

## Proof 1 result (2026-12-23): NOT passed, the design needs an addition

Test: `🔁️replica/🧪️tests/🔀️round-the-root.ts` with `🧫️fixtures/🔀️round-the-root.json` (patch `drafts/root-proofs-ts.patch`). Run on the TypeScript copy with the brake changes: 2 pass, 1 fail. The failing case is the finding. Proofs 2 to 4 are not started.

Paths below are under `🤝️shared-worktree`; line numbers are those of `S/c2`.

| Way | Where | Goes round the root? |
| --- | --- | --- |
| Relay, peer stores | `🗺️topology/📖️reader/🟦️.ts:82` `peerStorePathV1`; units `🗺️topology/🟦️.ts:348,382`; `🔁️replica/⌨️command/🟦️.ts:635` (`group.peers` or `--peers`); `🔁️replica/🛰️relay/🟦️.ts:127,192` | **Yes, shown by the test.** Peer paths are peer mounts, not formed by the root function and not checked. A relay whose own store is the new root copies the old root's journals into it, and a new member writes the old member's file into its tree. |
| Group server's own store | `🗺️topology/🟦️.ts:281,320` (`group.nfs.export`) | A further source of the store path, besides `storeMount`. The root function must cover it (read only). |
| Bootstrap archive of a peer | `🗺️topology/🟦️.ts:152` (`<first peer>/v1/bootstrap`) | A server provisioned from it gets the old root's archive (read only). |
| Mesh gate (ssh): `restart-replica`, `rebaseline`, `sync-on`, `sync-off`, `adopt`, ... | `🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs:1665`; healer `🚑️healer/🟨️.mjs:363-366` | The gate asks for no root. No verb carries tree files; `adopt` carries code (`:1125`, `:1151`). Access is the `authorized_keys` written from the roster of the own root (`:449`): closed once the new machine has provisioned from the new root (test case 3), open until then. An old healer sees the moved machine as silent in the old root and can `restart-replica`, `rebaseline` or `adopt` it in that window; `sync-on` passes the gate too (a person or a caller can send it; the plan of `healPlanV1` does not). |
| Code snapshots and boot programs `<store>/v1/bootstrap` | `🔁️replica/🥾️entry/🟨️.mjs:921,1735`; `🏃️daemon/🛟️supervise/🦀️.rs:137,304`; `🛡️resilience/🟦️.ts:902` | No: all below the machine's own store (read only). |
| Daemon self-update | `🔁️replica/🏃️daemon/🔄️update/🦀️.rs:112` | No: own store, or built from the own tree (read only). |
| Address sets | `🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs:478` | No: own store; they only say where to call, the key still decides (read only). |
| Remote build cache and workers | | Not traced. |

Additions the design needs:

1. Every store path is formed by the one root function, the peers' and the server export's too. Relay refuses a peer whose generation record is missing or differs, as for `--store`.
2. The seed copies no mesh roster. Revocations are copied. A moving machine provisions its gate keys from the new root before anything else starts.
3. The seed writes a code pin of the new build into the new root: without one there is no floor (`🥾️entry/🟨️.mjs:604,1437`), and an older sealed snapshot on the machine, which ignores the generation, could start and publish into the new root (read only, not tested).

## Part 5 decision of the coordinator

A join is refused by default, decided by content: only an empty or fully identical folder joins. Ignored and machine-local paths are not differences. The refusal names the number of differing files and how to go on, in English and German; confirmed, the machine joins receive-only and its differing files are kept under `lost/`. No percentage limit.

## The three additions as built (2026-12-23, TypeScript; Rust draft uncompiled)

- One module per language forms the root: `🔁️replica/🧷️sidecars/🕸️mesh/🫚️store-root/🟨️.mjs` and `🦀️.rs` (below the mesh, because the installed gate carries only its own folder). Root `g2` of the volume; record `v1/generation.json`; `machine.json` carries `generation`.
- Relay: forms each peer root from the peer volume; refuses own or peer record that is missing, differs or cannot be read; names the peer in English and German. Proof 1 case is green (`🔀️round-the-root.ts`).
- Gate (`🚷️gate-root.ts`): admits only a usable machine of the own root, and only with origin record, generation record and `machine.json` in place. `meshMoveV1` drops the old managed keys first, then writes the new keys and gate, then `machine.json`. Lines a person entered stay byte for byte (managed lines are the `restrict,... semio-mesh:<origin>` lines). Gate version 40. Provisioning never moves a machine.
- Law (`⚖️root-law.ts`): volume uses form the root or are named with a reason; files that take a root out of `machine.json` use the checked reader or are listed as **open** (34 files). The law shows the first half for all code and the second half only for new files and the converted readers.
- `meshMoveV1` and `meshMovePlanV1` are not wired to a command yet (`sync --on` is not built).
- Open: code floor (addition 3), remote cache, workers, archive (their questions), proofs b to d.

## Further conditions of the coordinator, to build after this report, in this order

Seeding and old state:
- Seeding reads only the files of the chosen tree. Nothing from old machine state: `state.ckp`, `state.wal`, their `.prev`, registers, list, cursors, `held-stale.jsonl`, `boot/proof-lost.jsonl`, `boot/drift-audit.json`, `replica-cut.json`, old attestations, head summaries. `lost/` stays, is not seeded, not deleted.
- A new build that finds old machine state starts without it. Test: old list from hours ago, tree changed since, new root: no put from that difference.

Lease (`sync --on`): refuses while a daemon of another build holds this machine's lease or runs for this worktree; names process id and build; ends nothing. A lease that cannot be read counts as held. Cases: old build with lease, own build with lease, dead process, unreadable lease; a made-up process list.

Receive-only start (extend the present `receive_only`, no second mechanism):
- Nothing is published until the tree equals the seed at a named cut, by content, machine-local and ignored paths left out; no file the seed does not have. `replica status` says the machine only receives, how many files are missing and what ends it, in English and German. Survives a restart.
- A file only the joining machine has is never published by joining, during or after. A file a person creates after joining is unpublished work, stays and is published when receive-only ends; the line between the two is the record of the tree at joining, not the file time. Edits made meanwhile are kept and listed.
- Dry plan: these files split into "known as deleted" and "unknown", newest change first, sums per folder. "Known as deleted" comes only from an optional evidence file in its own small schema (path, time of deletion, origin), made once at switch-on by a ticket script; it only labels. Missing or damaged: all "unknown". Other content or a change after the deletion: "unknown".
- Nothing moves before a person says yes to exactly this plan on that machine; a changed plan needs a new yes. Ignored files are not moved, touched, read or named; at most a count.
- Move to `lost/<record>/` keeps path, time, mode and content, reads the copy back and checks its hash before the original goes; an abort leaves each file in at least one place; thousands of files bounded and with progress. One command brings back a named file or folder; it then is a normal new edit; if something is at the path, it refuses.
- No answer: the machine stays receive-only, keeps its files, and `replica status` names the command.
- Cases, shared: only here before joining; created after joining; same path deleted before seeding and created anew after joining; abort mid-move; thousands of files. Red case to take over: `drafts/returns-red-test.patch` (`🪦️expiry/🧪️tests/🧟️returns.ts`), not yet taken over.

## "Off" under the new root (coordinator, 2026-12-23; not built)

Off stops everything, attestation and head summary included. A machine that is off writes nothing to the store: no head, no segment, no blob, no `attest.json`, no `ready.json`, no `access.json`, no address set, no roster entry. One thing remains: it answers when asked over the local connection. Others therefore see its files grow old; that is the meaning of off, and a reader must not treat it as a stalled or lost machine by writing anything on its behalf.

Case `off writes nothing and still answers` (shared, both languages): a made-up store with a joined machine; switch off; record every file of the store with content and modification time; edit the tree, let every periodic duty become due (head summary, attestation, ready, addresses, compaction, relay of its own origin), restart the daemon; the record of the store is unchanged, byte for byte and time for time. The same machine asked over the local connection answers with `sync: off` and its last published cut. Red with the rule broken: any one of those duties still writing while off.

## Preflight after the move (built)

Two paths. The volume (what is mounted) is the parent of a root of this generation (`storeVolumeV1`); the mount and option checks judge it. The root is what `machine.json` names; write probe, stray entries, access record, store disk space and the replica status use it. A `machine.json` without the generation fails the identity check with the switch-on sentence in English and German.

## The 34 open files of the law, sorted (2026-12-23)

Use the checked reader now (24 files changed): TypeScript and scripts (17, plus the preflight): claims, change journal, catch-up, sidecar crashes, remote exchange, power, worker-status script, accounts, status, topology publisher, edit-health wait, supervisor, resilience, topology script, emergency reclaim, launcher runtime, boot entry. Rust (6, uncompiled): file claims, fleet archive, dashboard store, cache facts, fleet-status context, doctor probes, through `🫚️store-root/🔢️generation/🦀️.rs` (std only, included by path, no new crate dependency). The daemon's `read_machine` was converted before. The supervisor and the boot entry run alone and repeat the rule; a test ties their number, the module's and the Rust one to the schema.

Safe (2: relocate and replica identity, which take a root behind `machine_of`) and not store related (8: they never take a root out of the file), lines as of today:

| File | Because |
|---|---|
| `⌨️cli/🧭️repo-cli/🚦️verbs/📣️replica-conflict-verbs/📍️relocate/🦀️.rs:59` | takes the root out of machine.json only behind machine_of, which refuses a file without the generation |
| `⌨️cli/🧭️repo-cli/🚦️verbs/🔁️replica-verbs/🪪️identity/🦀️.rs:32` | reads machine.json here for `key` only; the root is --store, the one of machine_of (which refuses) or platform_store (root function) |
| `🎛️dashboard/🌀️daemon/📊️fleet/🦀️.rs:549` | only the test module of this file names machine.json |
| `📚️library/🏗️build/🌐️remote-cache/🛰️fleet/📣️publication/🟦️.ts:32` | reads the group id only; the root arrives as publication.storeRoot from the caller |
| `📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts:2454` | reads the group id only; its root is the variable, read through the store-root module |
| `📚️library/🏗️build/🕸️graph/💽️persist/📤️publish/🟦️.ts:87` | reads the origin id only; context.storeRoot comes from fleetFetchContextV1 (fleetStoreRootV1, or the environment) |
| `🤝️shared-worktree/👷️worker-status/🟨️identity.mjs:122` | reads the origin id only; the root is the argument of the command line |
| `🤝️shared-worktree/🔁️replica/🏃️daemon/🔬️selfcheck/🦀️.rs:42` | writes the machine.json of a made-up worktree, with the generation, and reads none |
| `🤝️shared-worktree/🗺️topology/🟦️.ts:312` | names the file as the start condition of a service and never opens it |
| `🤝️shared-worktree/🗺️topology/🧭️addresses/🟦️.ts:424` | reads the origin id only; every root is a parameter of the caller |

Known limits: the law reads text, not data flow. It judges `machine.json` readers per file, not per read (a per-read rule needs data flow), so a second unchecked read in an already checked file passes, and a Rust file that hands a root to `origins_directory` passes as a whole. The failing test prints this limit (`limit` in the fixture, both languages).

## `SEMIO_FLEET_STORE_ROOT` is no second way (built 2026-12-23)

The variable is read in one place per language: `variableStoreRootV1` (`🫚️store-root/🟨️.mjs`) and `variable_store_root` (`🦀️.rs`). Unset or empty names nothing. A root whose record is missing, differs or cannot be read is refused; the message names the variable, in English and German. It never falls back to `machine.json` or the topology. All TypeScript readers (67 reads) and the Rust readers go through them; the dashboard's Rust readers meet in `origins_directory`, which applies the same check and shows its `fleet_store_unavailable` sentence. A new read elsewhere turns the law red (`variable` rule; cases `variableCases`).

A root found good stays good for the life of the process (TypeScript), so that a hot loop does not read a mounted store again and again. A record that disappears later is noticed at the next start.

## The boot program repeats the rule of the record (built 2026-12-23)

The boot program is installed alone and cannot import the module. `recordedStoreV1` in `🥾️entry/🟨️.mjs` is a repeat: it reads `<root>/v1/generation.json` and compares the generation; missing or unreadable means no store. Every root the program uses passes it (`--store`, the remembered `entry.json`, `machine.json`). The folder name is not judged. Two tests in `⚖️root-law.ts` tie the repeat: the generation number (schema, module, boot program, supervisor, Rust) and `the installed boot program judges by the record`, which runs the shared cases of the variable against it. The supervisor repeats only the generation of `machine.json`.

## The code floor (built 2026-12-23)

- Nothing is served, taken or started without all three: the generation record, the gate keys (gate) and the code pin. Missing and unreadable count the same; the reason is said in English and German.
- Code without the store generation is never published or started under a named store. TypeScript and the boot program repeat the rule; `🧱️code-floor.json` ties them and the Rust reader.
- Consequence: a switched machine whose store cannot be read does not (re)start its daemon. A daemon that runs already is not affected by this rule.
- Open: an old native binary that is already on a machine starts before any of these checks. Publication refuses code without the generation only in Rust `share_code`. Rust code is not compiled.

## The lease check of `sync --on` (built 2026-12-23)

`sync --on` refuses while a daemon of another build holds this worktree's lease or runs for it, and names process id and build. A lease that cannot be read counts as held. It ends nothing. TypeScript only; the native verb has no such check yet. Cases: `🔒️lock/🎟️lease/🔣️.json`.

## The receive-only start of a joining machine (built 2026-12-23, TypeScript)

What was there: a join with differing files set the rebaseline marker (`by: "join"`), held publication until caught up, then restored differing files to the head by itself and published files that were only on the joining machine. The last two break the rules above. The marker stays; `replica/🤝️join` extends it.

- At the join, `.cache/f/join/record.json` lists every tree entry that is not the seed's, with its content (`only-here` or `differs`). Ignored and machine-local paths are never listed, read or named. This record, not the file time, is the line between old and new: a path that is not in it is a person's work.
- While the record has rows, or files of the seed are still queued: nothing is published, listed paths are not touched, the marker stays. Both survive a restart.
- `replica join-plan [--evidence file]` changes nothing: rows newest first, "known as deleted" and "unknown", sums per folder, files edited since joining named apart, and the digest of the plan.
- `replica join-accept --plan <digest>` moves exactly that plan to `.cache/f/lost/join-<time>/`, in batches of 100 with progress: copy with mode and time, read back and compare, record, then remove the original. Another digest: nothing moves, a new yes is needed. Aborted: every file is in at least one place, and the same yes goes on.
- `replica join-restore <path>…` brings files or folders back, never over something that is there. A restored file is a new file.
- The evidence file (`version 1`, `deletions: [{path, deletedMs, origin, sha256}]`) only labels: "known" needs the same content and no change after the deletion. Damaged or absent: all "unknown". The script that makes it at switch-on is not written yet.
- When nothing waits and everything has arrived, the marker is lifted by itself; what was created or edited after joining is then published.
- `replica status` says that the machine only receives, how many files are missing, what ends it, and where moved files are.
- Order kept badly: this section was written after the first tests passed, not before the code.
