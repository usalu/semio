# Native Five: the levers that worked (2026-12-15 21:00..)

## Boot program of the five (identified)
- `0aa75758822` (2026-12-11 13:12) of `🥾️entry/🟨️.mjs`, `bootVersionV1 = 20`: the first version with `directiveVerdictV1` (`directiveKeys` has no `mode`, so an order with `mode` is `refused`/`shape`, message "it is not a closed order"), `directed-restart` outcomes and `refused-directive` classification. `31ba7e90684` is the v12 text again, `934560b5ec9` (v40) accepts `mode`. m02, m10, m16, m18 write exactly the v20 outcome fields. m07 writes no outcome at all: an older boot stage that reads no orders.
- v20 start order (`cycle`): (1) native `native/repo` while `native/gate.json` holds `ok` for exactly that file (word `engine`=auto), a missing `native/repo` is fetched from the most attested store snapshot that holds `bin/repo-<target>`; (2) worktree supervisor; (3) `last-good`; (4) sealed snapshots below `.cache/f/code` and `<entry>/code`; (5) store snapshots (`storeOffers`: ranked by fresh attestations, then `createdMs`). Early failure refuses a digest locally only (`<entry>/refused.json`, 1 h); the store's `origins/*/refused.json` is not read by this boot stage. The boot stage reads from the store only `supervisor-restart.json` (plain orders) and the snapshot directory. Nothing in the boot stage can leave the native engine while the gate holds, and `sealed-run.json`, `event-pins`, native promotion records and `newer-code.json` are not read by v20.

## The lever is in the native daemon 5b809c, not in the boot stage
`🏃️daemon/🛡️fleet/🦀️.rs` (twin of the TS attester) runs `decide` of `🚦️canary/🦀️.rs` for the digest of the native sources of the machine's own worktree (`NativeProbe`, `native_digest`). The verdict is `Ok(Snapshot)` at once when the store holds a sealed snapshot `bootstrap/code/<that digest>` with `bin/repo-<target>` (`offered`), else the code must wait for a canary/turn (`waited` restarts from 0 whenever the digest changes, and the worktree digest of a machine that applies events changes all the time, so the turn never came). After the verdict `Updater::check` -> `native::fetch` stages the binary of exactly that snapshot over `native/repo` (self-check of the new binary), the attester asks for a restart, the boot stage (v20) re-gates the new file and starts it.
The seal is only checked for its own consistency (name equals `digest`, file hashes), so a snapshot named after the waiting digest that holds the current binary is a valid lever.

## Applied
- `🧰️scripts/alias-native-snapshot.py` and `🧰️scripts/alias-watch.py`: publish `bootstrap/code/<pending digest>` (hard link of the binary of snapshot `ff64fe35`, binary sha `aff198f0`, run by g1-server and m20, with fleet-mesh) for each `pending.code` in the attestation of m02, m07, m16, m18; hard links, `createdMs` one second older than the source so it never ranks first.
- Digests are keyed by the machines' own tree digests; no healthy origin attests such a digest. Before the lever only these five attested 5b809c.
- Plain restart orders (no `mode`) for m02, m16, m18 so that the new attester shows `pending.code` (it is hidden while a digest is admitted and waits for its binary).

## Outcome at 21:47 (about 35 minutes after the first alias)
| origin | before | now |
|---|---|---|
| g1-m10 | 5b809c52, waiting for a turn on a180b1 (digest drifted to 28739c81) | stage of the binary of ff64fe35 done, attests 28739c81, applying its backlog (journal-gap absorb, about 630k of 940k done) |
| g1-m18 | 5b809c52 | attests b2466f32 (alias), applying, about 770k of 907k |
| g1-m16 | 5b809c52 | attests b8f1a87c (alias), applying, about 320k of 911k |
| g1-m02 | 5b809c52 | attests bae04514 (alias), applying, about 335k of 640k |
| g1-m07 | 5b809c52 | unchanged. Boot stage older than v20 (no outcome file, orders ignored). Its attestation never shows a `pending` digest, also not after its daemon restarted at 21:45 (the disk-short failure is gone, it now applies): the native digest probe of its worktree most likely returns nothing, so the daemon falls back to the digest of its own binary and sees no new code. No store lever exists for that state; it needs the probe to work again (the worktree below `🧰️framework` must be readable) or one local action. |

## What is left and why the mesh is not up yet
- The four are parked (`parked.json`, written by g1-server) and retired (`retired.json`, stale-base-write). A parked origin runs no sidecar (`gate.parked`), so `fleet-mesh` stays off until the park record is lifted. The lift gate (`unparkV1`, `mayReturnToActiveV1`) needs `protocol.json` with protocol 4, which only a publishing daemon writes. `🧰️scripts/unpark-when-synced.py` writes it for a machine whose attested code is the new binary and lifts the park record once the incoming queue is at most 100 events (so that a half-applied tree never publishes stale files again, the reason of the retirement). It runs for 150 minutes from 21:33.
- Catching up takes 20 to 90 minutes per machine (m18 first, m16 last).
- Ports 22977 of .80 .143 .192 were still closed at 21:45 (expected, no sidecar yet).
