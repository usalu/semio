# ⏪ g1-m13 Bulk Revert and Stopped g1-m05 Replica (2026-12-13)

## Symptoms

- 12-13 02:29 onward, every attempt of the native FEM wasm pipeline failed, each time on a different missing API:
  - the hub `Cargo.lock` listed `semio-s-artifact-stdio-xlsx-base-snapshot-model` twice;
  - `crate::batch_digest` was unresolved in the one-item operation wire;
  - `execution_contract_of` and `BoundedOneShot` were gone from the action bus;
  - `bounded_one_shot_reduce` was missing;
  - `take_view_cache` and `put_view_cache` were missing.
- The replica on g1-m05 had not started since 12-12 22:42Z. Its worktree code self-check failed: `schema.definitions.GitPolicy.const` was undefined. The store's green code `bf42413425ab` did not fetch, and the `last-good` code is incomplete (`replica/⌨️command/🟦️.ts` is missing). So g1-m05 neither applied nor published for 4.5 h. The healer g1-m08 logged it as silent for 226 min and sent wake-on-LAN.

## Root cause

On 12-12 between 04:05 and 04:11Z, g1-m13 published 2,056 puts. 1,263 of them wrote content that an older event of the same path already had, over a newer head, and each carried `base` = the current head. To a receiver they therefore looked like ordinary edits. g1-server retired g1-m13 at 04:22Z (`stale-base-write`). Receivers refuse only puts made after a retirement, so the whole revert wave had already been applied across the fleet.

Audit with `origin-republish-audit.mjs g1-m13 2026-12-12T03:30Z 2026-12-12T05:00Z`:

| Verdict | Paths |
|---|---|
| revert, a later event already put the path back (local = previous head) | 963 |
| revert, later events, local is something else (g1-m05 lag) | 103 |
| revert, nobody touched it since (still reverted fleet-wide) | 184 |
| revert, later events exist but g1-m05 has not applied them | 10 |
| revert, no later event, local is something else | 3 |
| genuine edit (base = head, new content) | 208 |
| first put | 585 |

Among the 194 still-reverted paths, two explain the breakage directly:
- `🚧️boundary/🧬️schema/🔣️.json`: reverted to the 12-09 g1-m14 content, which has no `GitPolicy`. The boundary code from 12-12 03:11 reads it, so every daemon's self-check of new code fails ("restart-refused" at 22:00Z on g1-m05).
- `⚛️reactor/🪟️surfaces/🦀️.rs`: reverted to the 12-11 04:01 g1-m01 content over g1-m05's 19:04 version, so `take_view_cache` and `put_view_cache` are gone.

`🎯️action-bus/🦀️.rs` is older damage. Its fleet head since 12-11 04:52 (g1-m08, the 12-11 bulk revert) lacks the 12-10 per-key `execution_contract_of` and `BoundedOneShot` design that both FEM factories implement.

## Fixes on g1-m05 (local; not yet published, see below)

| Change | Source |
|---|---|
| The 194 still-reverted paths are back to the head the revert displaced. `restore-reverted.mjs` checks that the local file still hashes to the reverted content and the store blob to the displaced head, and keeps the replaced copy under `C:\t\sync-backup-2026-12-13\m13-revert`. | `S:/v1/blobs` |
| `🎯️action-bus/🦀️.rs` restored to the 12-10 06:37 copy, with `BoundedOneShot`, `bounded_one_shot` and per-key `execution_contract_of`; the replaced copy is at `C:\t\sync-backup-2026-12-13\🧰️framework\🔨️modules\🎯️action-bus`. | `.cache/f/lost/1797000622036-000000-g1-server` |
| `📥️lifted/🧵️operation-wire/🦀️.rs`: five `crate::batch_digest::` paths now point to `semio_os_store_canonical_json::batch_digest::`, because the file compiles in the lifted crate since 12-12 00:41. | edit |
| Hub `Cargo.lock`: the stale stanza of `semio-s-artifact-stdio-xlsx-base-snapshot-model` (without `semio-s-artifact-stdio-contract`, which its manifest declares) was dropped. | edit |

After the restore, the g1-m05 replica started from worktree code again (02:28Z) and is applying the fleet backlog.

## Open for the fleet operator (g1-server)

- g1-m05 has been retired since 12-10 23:34Z without `autoLift`, so its publishes are held, including the 194 restores. Lift it with `sw-retire.ts g1-m05 undo` once it attests `publishCode` 2 with an inbound queue of at most 200. Under `probation` every restore differs from the fleet head, so receivers would drop it and retire g1-m05 again.
- At 04:21Z g1-m05 attested `publishCode` 2 with inbound queue 0, so the undo condition holds. Its daemon, however, holds 3,155 local changes (mostly matrix output of this ticket, but the list cannot be inspected), so I did not lift it myself.
- Alternatively, republish the 194 restores from a healthy origin. The list with the displaced heads (sha256, blob present) is `🗑️generated/revert-1213/still-reverted.json`; regenerate it with the audit script above if the generated folder is gone.
- The 103 + 10 rows that "g1-m05 has not applied" clear on their own as g1-m05 drains.

## Robustness added

- `fem-wasm-pipeline.sh` heals a duplicated lock stanza by itself: it drops every stanza of the package with `lock-heal.py`, and `cargo metadata --offline` regenerates it from the manifest.
- `origin-republish-audit.mjs` (one origin, one window, verdicts against each path's previous head) and `restore-reverted.mjs` (hash-checked restore from store blobs) make the next bulk revert a two-command repair.
