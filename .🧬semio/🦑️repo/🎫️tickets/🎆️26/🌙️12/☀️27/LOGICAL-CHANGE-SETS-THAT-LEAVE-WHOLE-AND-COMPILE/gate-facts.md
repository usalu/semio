# 🚦️ Gate facts: checking files that exist only in this checkout (27 December, read and measured)

`B` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`, `O` = `B/🌐️remote-execution/🚀️offload`.

## Which way sends the author's own bytes

| Way | Bytes travel | Falls back to local work | Evidence |
|---|---|---|---|
| Checkout gate `offloadCheckoutTestV1` with an overlay (kinds `typecheck`, `cargo`, `tests`) | **yes**, by content hash, against a declared base per file | **no**: it answers `local` and leaves that to its caller | `O/🔬️checkout-test/🔌️client/🟦️.ts:67-68`, `📐️policy/🟦️.ts:34`, `👷️worker/🟦️.ts:142-154` |
| `runRemoteOperationV1` (library, any catalogue operation) | yes, it takes `overlay` | no | `O/🛰️remote-operation/🔌️client/🟦️.ts:100,236` |
| `repo fleet run --on any typecheck\|cargo check` (CLI) | **no**: passes no overlay, the worker checks its replica | yes, on `worker-checkout-unavailable`; forbid with `SEMIO_FLEET_RUN_FALLBACK=off` or name a worker | `O/🛰️remote-operation/⌨️command/🟦️.ts:180-186`, `🧬️schema/🔣️.json:288` |
| `repo typecheck` (fleet by default) | no: base = after = own digest, the worker must already hold the bytes | **yes, every fleet problem**; no option forbids it | `B/🛰️fleet-run/🟦️.ts:51,96,104`, `B/🔬️typecheck/⌨️command/🟦️.ts:126,139` |
| `repo stage typecheck` / `stage cargo` | not sent: overlay on this machine | is local | `B/🚉️land/🎭️stage-run/🟦️.ts`; 36 run records below |
| Land's fleet port `landRemoteFleetV1` | yes (`typecheck`, `tests`; no `cargo`) | the caller runs `unavailable` here; `SEMIO_LAND_REMOTE` only switches the fleet off | `B/🚉️land/🛰️remote/🟦️.ts:11,44`, `🔣️.json:72` |

The gate therefore uses the first way. It has no local path at all. The scheduler never gives a request to its own origin (`📐️policy/🟦️.ts:115`); the port also drops an answer of this origin unless the policy `runHere` allows it.

## When no worker is free
- Checkout gate: `{kind:"local",reason:"no-idle-machine"|"queue-timeout"|"no-compatible-worker"}`, at once with `queue:false`. Land waits only if the scheduler predicts room within 60 s.
- CLI, measured today: after 26 s `no worker could take the operation: no eligible worker has 3072 MB of available headroom (MB): g1-m15 2099, g1-m07 1859, g1-m21 448, g1-m11 350, g1-m18 0`, exit 2.

## Trial (one, 27 December, about 04:55 local)
`SEMIO_FLEET_RUN_FALLBACK=off repo fleet run --on any typecheck -- B/🛰️fleet-run/📖️texts/🟦️.ts`: **no worker answered**, wall 26.2 s, the answer above, run `20261227T035532020Z-78541-l7tvrk`. Nothing was compiled here.

## Durations on record (`.cache/f/runs/*/run.json`, 8,835 runs)

| Command | Runs | Wall time |
|---|---|---|
| `repo stage typecheck` (hub) | 36 (2 passed, 29 red) | passed 534 and 536 s; red p50 641 s, p90 2,726 s |
| `repo typecheck` (hub) | 9, all red | p50 1,075 s, min 452 s |
| `repo fleet run … typecheck` | 55 | **none passed**, no successful worker duration exists (54 refused or unavailable, p50 6 s) |
| `repo fleet run … cargo check` | 148 | none passed (8 ended with exit 1, p50 64 s, max 531 s; 140 with exit 2) |

Compiler seconds inside these runs (same totals lines): 2 files 450 s, 3 files 211 s, 174 files 83 to 515 s, 229 files 211 s. **The number of files does not decide the time**; load on the hub does, and probably program loading.

## Fastest useful check per language
- **TypeScript**: `typecheck -- <members>`, which checks members and their direct importers (`B/🔬️typecheck/🟦️.ts:162`, one level). Members only (`--no-importers`) is not carried by a checkout gate, and the records give no reason to expect it to be faster (2 files, 0 importers: 450 s). Duration on a worker: **unknown**.
- **Rust**: `cargo check -p <member crates and direct dependents>`, one per Cargo workspace (`👷️worker/🟦️.ts:65`). The crates alone would be faster but miss broken callers. Duration on a worker: **unknown** (no passing record).
- So the 10 minutes are not yet backed by a worker measurement. Count `unchecked` by `cause`; `no-worker` is a capacity problem that a faster check does not solve.

## Limits of the verdict
- A worker must hold the base of every member (`published` in the port options: the journal head, or `before` of the group log). Otherwise it refuses.
- Cargo reports only the first error of a crate (`B/💥️broken/🟦️.ts:170`): a member's error behind an older one in the same crate is not seen.
- A member crate that a broken dependency kept from compiling is `unchecked` (`refused`), not passed.
- "Green before" is a second run of the failing files without the members, only after an error outside the members.
- Importers of a deleted or data member are found through relative imports only (`B/🔬️typecheck/🟦️.ts:130`). `.js`, `.jsx`, `.cjs` and `.cts` files are not checked by `repo typecheck`, so the gate asks nothing for them.
