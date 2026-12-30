# 🚦️ Switch-on conditions and their tests

TypeScript runs were made in `scratchpad/brake-green` (n2 plus the changes below) with `tools/t.sh`. **No Rust was compiled**: every Rust line is checked by reading, a `rustfmt` parse check and `git apply --check` against `S/c2`.

Paths below are under `…/🤝️shared-worktree/🔁️replica/` (`R`). Drafts: `drafts/brake-rust.patch`, then `drafts/switch-on-rust.patch`.

## Results per gap

| # | Condition | Tests (`R/🧪️tests/`) | TypeScript result | Red shown | Rust (not compiled) | Faults found |
|---|---|---|---|---|---|---|
| 1 | Off is the emergency brake | `🚨️sync-brake.ts` (8), `🚨️sync-bound.ts` (8), `🔇️sync-switch.ts` (11) | 8/0, 8/0, 11/0 | brake: 1 pass 7 fail before the repair; bound: 7 fail with the switch ignored | `🚨️brake.rs` (4), bound case in `🚦️switch-on.rs` | switch asked once per turn only; an unreadable switch kept the last answer; publish acts, append, deletions, clashes, code sharing went on after off |
| 2 | Unknown base over another machine's live head never publishes | `🕳️unknown-base.ts` (18) | 18/0 | 7 fail with the base rule broken, 5 fail with the link rule broken | 1 case (head not yet folded, three roads) | a **link** put over another machine's head published without a base, both languages |
| 3 | Stalled sets released or held, listed at 300 s | `🧱️stalled-sets.ts` (10), oracle `🐍️stalled-sets.py` | 10/0 | 4 fail without the records, 2 fail without the listing | none added | none |
| 4 | Order across save rounds | `🧱️save-order.ts` (4) | 4/0 | 1 fail with the limit halved, 2 fail with the hold removed; the first-round order case has no rule to break | none added | none in the code; see "Order" |
| 5 | Bytes prove nothing, set puts and deletes | `🧳️bytes-prove-nothing.ts` (6) | 6/0 | 4 fail with "a blob proves it" | 1 case in `🚦️switch-on.rs` | none |
| 6 | Who may take part | `📶️floor.ts` (11), oracle `🐍️floor.py` | 11/0 | 6 fail with every build admitted | 1 case in `🚦️switch-on.rs` | nothing stopped any build |
| 7 | Commands of switching | `🔌️switch-commands.ts` (12), oracle `🐍️switch-commands.py` | 12/0 | 2 fail with the on/off check removed | none (no Rust verb) | `sync --off` refused on a worktree without `machine.json` |
| 8 | 1 or 4 files publish, replaced content under `lost/`, shown | `🧱️publish-base.ts` (20) | 20/0 | 1 fail with the note removed | none added | none |

## 1. The bound

`SyncSwitchPolicy` of `R/🧬️schema/🔣️.json`: `boundSeconds` 5 (also in `🧫️fixtures/🚨️sync-brake.json`), `readMilliseconds` 250. The switch is thrown at the first effect of the operation; the case asserts that the last write or publication is at most 5 s later and that the operation stopped short.

| Operation | Measured | Longest step that cannot be interrupted | Does 5 s hold? |
|---|---|---|---|
| publish round (700 files) | 0 ms | one journal append (≤ 256 events); in the acts, one copy to `lost/` plus one file write | yes for publications. A large file is still hashed and uploaded as a blob after off; a blob without an event publishes nothing |
| full walk | 0 ms | the walk writes and publishes nothing; then as above | yes |
| deletions (600 of 3000) | 0 ms | one append (≤ 512 deletes) | yes |
| incoming round (400 files) | 0 ms | one file write; the files already in flight (concurrency) finish | **not for a file whose write takes over 5 s**; file size has no limit |
| sets (6 of 40) | 0 ms | one set commit, ≤ 256 files and 64 MiB, whole | yes on a healthy disk; a slow volume or a virus scanner can exceed it. TypeScript does not stop staging, Rust does |
| join from a snapshot (400 files) | 12 ms | as incoming; `join` itself returns about 2 s later (its idle rounds) | as incoming |
| code snapshot sharing (300 files) | 267 ms | one file copy, or the final seal write, fsync and rename | TypeScript yes. **Rust no**: `code::publish` is one call that copies the whole snapshot; the switch is asked only before it |

Not measured: the follow phases between the first switch check and the apply (release, absent, quarantine), the daemon's periodic store maintenance, and the `indexHost` emit (the slice 2 work removes it). The Rust times are not measured; only the publish round has a Rust case. One code-sharing run failed once and passed in the three later runs.

Where the switch is asked in Rust before the drafts: daemon turn (`🏃️daemon/🦀️.rs`, `clock.sync`) and the healer gate (`🏃️daemon/🔄️update/🦀️.rs`); engine publish and follow never asked. Effects that go on while off and are harmless (machine-local or own origin): attestation with `sync:false`, status, summary and health records, state persistence.

## 4. Order

The churn gate releases a file that is rewritten all the time after about 30 s, then 90 s and 210 s, and the others leave with it. So "a file that never settles" does not occur through the gate; the case holds the file undecided across the limit and saves the second file late. Inside one round the journal order is path order, not dependency order: the round is one append, so the case asserts order only across rounds.

## 6. Who may take part

Today's live code: protocol 4 is only an advertisement (`origins/<o>/protocol.json`) that gates set marks and `kind`/`reassert` fields. Nothing stops a build from writing or applying. A live (old) build meeting a store with `v1/floor.json` **ignores the file and keeps publishing and applying**. It stops reading an origin only on a journal line it cannot parse (unsupported version or unknown field: it throws).

New closed rule: `v1/floor.json` `{version:1, protocol:N}`. No file admits every build; torn, unreadable or unknown shape admits nobody. A build below the floor does not open the replica, and a running one publishes and applies nothing from its next round; it says so in English and German. Only `sync --on --require-this-protocol` raises it, never lowers. It protects only against builds that carry this rule. Not gated: `compact` and `snapshot`.

## 7. Commands

`sync --on|--off`, `sets release|withdraw` and `rounds release` are answered by TypeScript only (`R/⌨️command/🟦️.ts`). The Rust command tree has no such verb under `replica`. How the `repo` binary reaches the TypeScript command for a person was not found: **open**. `sets release` and `--off`/`--on` are tested through the command; `rounds release` through `releaseTakeBackV1`, not through the command; `sets withdraw` has no new case.

## 8. Shown

"Shown" is one `kept` event per file, reason `take-back`, with the `lost/` path, in both languages. It is not listed by `status` or `conflicts`.

## Other open points

- Rust `seed`/`join`/CLI verbs now obey the switch (`identity::locked`); Rust shows no message when a running replica falls below a raised floor (it holds; opening says why).
- Rust link hold retries without a note.
- `open_sets`/`openSetsV1` (roll-forward of a half-committed set after a crash) has no caller in either language.
- Not written, as asked: returns counter, local journal copy.

## Regression

TypeScript, TypeScript and JSON changes: `drafts/switch-on-ts.patch` (against `S/n2`, `git apply --check` passes on `S/c2`).

| File (`R/`) | Result |
|---|---|
| `🧪️tests/🟦️.ts` | 95 pass, 2 fail: both spawn the oracle with no Python interpreter in this copy (`Executable not found in $PATH: "null"`), so the rest of those two tests did not run |
| `🧓️stale-base` / `🕳️blind-puts` / `🧩️kept-clash` | 8/0, 4/0, 30/0 |
| `🚪️publish-gate` / `🚧️queued-publish` / `👀️unpublished` | 5/0, 5/0, 2/0 |
| `🧵️module-hold/🧪️tests/🔗️replica.ts` | 4/0 |
| `🧳️change-sets` / `🧳️change-sets-fleet` | 7/0, 9/0 |

Not run: the other suites of the module (operator, boot, resilience, tiers, journal) and any typecheck. The wider suites above ran before the one later edit, the timing printout in `🚨️sync-bound.ts`.
