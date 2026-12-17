# `repo fleet mesh call <origin> adopt <digest>` failed with "stream ended early"

## Root cause

The gate verb `adopt` reads the sealed snapshot from its stdin (`F <bytes> <sha256> <path>` frames, then `E <digest>`). The CLI `mesh.mjs call` (what `repo fleet mesh call` runs) passed no `stdin` to `meshCallV1`, so ssh got `stdio: ignore`, the gate read an empty stream and answered `stream ended early / Strom endete vorzeitig`. Only the healer (`adopt-code`) and ticket scripts streamed the snapshot. Not a size, buffering or timeout problem, and the peer's old gate is fine: the fix is purely on the sending side, the wire protocol is unchanged.

## Fix

- `mesh/🟨️.mjs`: new `meshAdoptStdinV1(storeRoot, digest)` streams `<store>/v1/bootstrap/code/<digest>` with back pressure and refuses (before connecting) a digest that is not a sha256 or has no sealed snapshot. The CLI `call` uses it for `adopt` (timeout 900 s); `meshGateVersionV1` 26 -> 27 so the installed gate copy is replaced.
- `mesh/🟨️.d.mts`: declaration. `healer/🟨️.mjs`: uses the same helper instead of its inline copy.
- Test `mesh/🧪️tests/🟦️.ts`: the client stream round-trips through `meshAdoptV1` (300 kB file, manifest verified) and bad digests throw. Mesh suite 50 pass, healer 2 pass.
- Coordinator gate copy refreshed with `bun mesh/🟨️.mjs provision` (mesh.mjs now version 27).

## Delivery (snapshot c3d1032b...)

| worker | adopt | collect | result |
|---|---|---|---|
| g1-m12 | ok (3858 files, gate refreshed) | ok: dangling `node_modules` link retired | crash loop gone; now blocked in stage dependencies 3/5: `Node.js provisioning failed` (new, unrelated fault) |
| g1-m17 | ok | ok: remnant folders g, d, t, s, o.broken* removed; `restart-replica` done | still `lstat .cache/b/o/image.json`: `o` is not a remnant (it holds a backing but no receipt), so the remnant rule leaves it. Open: needs a rule for a receiptless unmounted image (or `repo` birth of `o`); peer paths are `protected` for listing/read so it could not be inspected |
| g1-m16 | ok | ok | ready earlier, now stage native 1/5 `Exact canonical persistent Native publication required .cache/b/r` (image r schema) |
| g1-m01 | ok (gate current) | ok | daemon alive, bootVersion 47; `retired` by the operator, only the operator lifts that |
| g1-m05 (Windows) | ok (gate `newer-kept`) | ok (disk floor not reached, 22 GB free) | already bootVersion 47, rebaseline marked, replica restarting (exit 74); `retired` by the operator |

Not done: lifting retirements (operator only), a rule for receiptless image `o`, m12 Node.js provisioning, m16 image `r` receipt.
