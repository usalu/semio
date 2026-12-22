# Bitmap launch blockers, 2026-12-22

Command: `SEMIO_OFFLOAD=never repo dev playground bitmap react prototype` (fleet offload still hangs, see earlier notes).

## Launch 6 (native build run `w3lhusd`)

- 876 units compiled in a new lane `pb4b606`, then pass `prototype-00-lean` exited 101 for `semio-hub-wfc-component` (`components/runs/w3lhusd/r/report.md`).
- The console log was lost: a helper agent deleted the ticket's `🗑️generated` folder while the launch was still writing to it. The run report does not keep compiler stderr, so the error text could not be recovered.
- At that time the memory guard was suspending units (swap 6.9 GiB): a hung Activity Monitor held about 9 GiB of compressed and swapped memory. It did not answer a quit request, so it was terminated. Swap dropped to 0.7 GiB.

## Launch 7: endless wait for compiler image headroom

- It waited in `compiler-writer:headroom` with 3.61 GiB free of the 4.00 GiB required.
- Every launch gets a new snapshot source root, so a new lane `origin`, so a new lane: `p335e06` (3.5 GiB, launch 5) and `pb4b606` (1.8 GiB, launch 6) can never be entered again (`sameOrigin` in `planPoolAcquireV1`, `enterLaneV1` throws on a different origin).
- `holdLanesForWaitingRunV1`, called before each relief by the waiting run, renewed the restart hold of every held lane of the same session, whatever its origin. The stale lanes therefore stayed held for as long as the run waited, and the run waited forever.
- Fix in progress: the waiting run holds only lanes whose origin matches its own. Notes in `waiting-run-origin-hold.md`.
- `removeLaneV1` correctly refuses restart-held lanes, so nothing was removed by hand. Launch 7 was stopped to let the holds lapse.

## Structural limits (not changed)

- The compiler image is a fixed 12 GiB funded child, and no supported regrow exists (`compiler-image-storage-gate.md`). A cold wfc component lane (about 3.5 GiB), the final pass prediction (about 3 GiB plus a 2 GiB reserve) and the shared stores (cargo registry, published outputs, about 3 GiB) leave almost no slack.
- `cargo/home/registry/src` (about 1.2 GiB) is re-extracted by every build, so deleting it only helps until the next build.

## Launch 8: compiler child rebirth crashes

- Another worker added an opportunistic compiler-child rebirth: every compiler-lane command start retires the 11776 MiB child and births it again at the quoted 16282 MiB when the child is idle (`.🧬semio/.../☀️22/GIS-PLUGIN-END-TO-END/compiler-child-rebirth.md`). This would also lift the fixed 12 GiB limit above.
- On the real child it throws `Unknown entry exceeds exact Native creator inventory` in `retirePersistentNativeFundedChildV1` → `verifyStage`. The child directory holds `custody.json` (compiler image custody record, added Dec 20) and `substrate-birth.json` besides `fixed.dmg`, `image.json` and `m`, and the persistent retirement roster allows only those three plus the staged receipt. The check runs before any detach, so the child stayed mounted and intact.
- Since the rebirth runs at every compiler-lane command, every playground launch and `repo cargo` now dies at this point. Fix in progress: `funded-child-custody-roster.md`.
