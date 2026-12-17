# 🌆️ Status 2026-12-13 evening

## Build and activation
- The fourth full rebuild (`g3d-rebuild-all.sh`, `G3D_GRANT_MB=1900`) finished at 21:51 with rc=0. It built flow, math and brep, then ran the chain component → session → prepare → activate.
- The third attempt failed only on the stage time limit. `g3d-native-dev.ts` gave the stage `comp-flow` the 90-minute limit because it matched only `component*`. It now matches `comp*`, which gives 6 h.
- Source admission was the slow part of that build: compiler CPU about 10%, and the units on the build's critical path each waited about 60 s.
- The receipt now activates `flow`, `flow-extension-brep`, `flow-extension-math` and `procedural`. The server was restarted (`g3d-serve.sh`).
- The new component has no debug-assertion strings, and the jco monotonic-clock leaf rewrite is present.

## Probe (`g3d-probe.ts "" 60`)
All 7 nodes are Evaluated. Timeline: t+1.6 s `EEEQCQE`; t+10.6 s `EEECEQE`; t+14 s `EEEEECE`; t+32.6 s all `E`.

## Journeys, 1213d
- mount, examples and inspection pass in en and de.
- evaluate-mesh-workbench, evaluate-box-fillet, edit, undo-redo and export fail in en and de, all on the same cause: "treeitem Evaluated count 4, expected 7 (or 5)" within 5–6 s phase budgets.
- This is a latency failure, not a functional one.

## Profile (`🗑️generated/profile-1213d`)
- The page is idle; the page pump fix is effective.
- The procedural shard worker is 98% busy through the whole run, including after settle (t+42 s and t+52 s).
- About 70% of the worker is wasm. The rest is jco task glue: `_lowerImportBackwardsCompat`, `AsyncTask`, `createSubtask`, `_withGlobalCurrentTaskMeta`, plus the shim `now`.
- Import count (`g3d-import-count.ts`): `semio:framework/pure#operationClockUs` (`_trampoline49`) was called 7.0 M times in 40 s, about 175 k/s, one per about 6 µs of guest work. The next import is about 700/s. So an operation-clock path bypasses `ClockStride`.
  - Delegated; report in `📓️operation-clock-reads-1213.md`.
- After settle, a page↔guest cycle continues: `surface-visible` / `patch-ack` → `more-work` with `send-message` and `dispatch-action:64`, with 25–110 ms guest turns.
  - Delegated; report in `📓️post-settle-spin-1213.md`.

## 2026-12-14 night: procedural rebuilt with clock-stride and unmoved-ledger fixes

- The procedural chain finished at 02:22, with rc=0 for component, session, prepare and activate. Component compile took about 105 min under a 1900 MB grant. Units needing about 3 GB serialized the build, and CPU sat around 10–16 %.
- Import count (`g3d-import-count.ts 40`): `operationClockUs` made 44,721 calls in total, then stayed flat from t+10 s to t+40 s. The previous build made about 7.0 M calls in 40 s. The worker now parks after settle.
- Activation then excluded flow, math, brep and the other guests as `incompatible`. The fix touched host-guest contract files: `🧵️job/⏱️context/🦀️.rs`, `🛬️owned`, `🪙️retirement-pump` and `🪜️stride`. Because of that, the receipt held only `procedural`, the flow descriptor 404'd to HTML, and the probe stalled at 4/7 nodes.
- Next: rebuild flow, math and brep (`--memory=3500`), then run `g3d-chain.sh session`. After that, rerun the import count, the probe and all journeys.
