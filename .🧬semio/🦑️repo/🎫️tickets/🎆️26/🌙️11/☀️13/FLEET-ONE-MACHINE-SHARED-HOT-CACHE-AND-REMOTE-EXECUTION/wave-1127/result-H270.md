not ready: nothing to stage, N1 is already closed in the live tree (no split needed)

# H270: N1 `semio-plugin-interpreter` source boundary

- Live check at 16:20 (11/29): `bun repo cargo --store=shared --configuration=prototype -- check -p semio-plugin-interpreter` on the coordinator (nice 10) passed the source-boundary admission and compiled: `Finished prototype profile in 3m 39s`, 139 units. Only 2 dead-code warnings (`take_results` in `instruction-execution`).
- Measured with the admission's own `readRustSourceClosureV1` (script in scratchpad h270/count.ts, all.ts): lib 15 files / 163,338 B; lib+test cfg 26 / 187,038 B; `-instance` 9 / 119,333; `-runtime` 18 / 231,287 (test cfg 36 files, not refused). All are under 32 files / 262,144 B.
- The reported 21 files / 263,281 B could not be reproduced. It was seen on g1-m15 at 20:50 (11/28), probably with the RCF proof overlay or before the 21:25 (11/28) and 14:41 (11/29) commits. Nothing in the live tree reaches it.
- Headroom note: `semio-plugin-interpreter-runtime` is at 231,287 of 262,144 B (88 %); split its `owned-runtime` (43 KB) and `call/unit` (36 KB) members first when it grows.
- Never ran: tests of the crates (no change made); the fleet-side status (`repo fleet status`) was not re-read.
- No files changed, no stage created.
