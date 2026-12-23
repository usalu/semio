# 🌐️ Draw playground baseline, 2026-12-22

## Status
No playground is running. No acceptance run, no latency numbers. Stopped on the coordinator's hold (16 GB machine swapping, repo install first).

## Steps
| Step | Result |
|---|---|
| `repo ./📜️script.ts dev playground draw react prototype --source-cut` | exit 1, `Unknown playground variant: draw` (`🗑️generated/serve-1.log`) |
| `repo run workspace:components -- describe draw --profile prototype` | stopped by me after about 14 min, exit 143, still in `graph.host.plan`; no compile seen, nothing written (`🗑️generated/describe-draw.log`) |
| Acceptance en, de | not run |
| Latency probe | not run |

## Cause of the exit 1
- `APP_CHANNEL_VERSION` is 26 in `🧰️framework/🔨️modules/🧾️app-channel/🔢️request-sequence/🟦️.ts` (25 in the commit before HEAD).
- The committed descriptor `🌎️hub/🧩️compositions/🖍️draw/🧩️component/🔣️.json` says 25.
- Catalog generation withheld all 75 plugins as stale, so no `draw` variant exists.
- Not a source-cut failure from files changing underneath.

## Next
1. After the hold: `repo run workspace:components -- describe draw --profile prototype`, then start the playground again.
2. `flow-extension-draw` is stale too. Whether the draw playground needs it or other plugins is not checked.
3. The `dec22b` compiler hang did not get a chance to recur: no guest compile was reached.

## Machine at stop (17:24)
10 cores, load 9.53 11.89 11.06, swap 2681 MB of 4096 MB used.

## Preparation for the first walk (22:02)
- `node check-imports.cjs`: exit 0, 5614 modules (`🗑️generated/check-imports.log`).
- Blocking on the React path: `🕸️NodeGraph/⏳️evaluation/🟦️.tsx` does not exist; `🕸️NodeGraph/🟦️.tsx:58` imports `graphEvaluation` and `GraphEvaluationBar` from it.
- Not blocking: `🔌️codec/🧵️send/📜️script.ts` absent, imported only by a test; six type-only names with no definition (`CapabilityText`, `DockSkeleton`, `DockTab`, `PersistedAnchor`, `DockState`, `SpawnedWorkspaceStoreV1`), five of them imported by `🏛️ShellHost/🪞️agent-shell-state/🟦️.ts`.
- wgpu only: `cancelIsolatedJobByLedgerKey` (`🧾️job-ledger-bridge/🟦️.ts:3`), `requestPageCanvasOriginalDecode` (`🖼️canvas-original-decode/🟦️.ts:3`).
- `.claude/launch.json`: added `draw-react-source-cut` (port 6064).
- Draw descriptor still says channel 25. Re-describe waits for the clean-libraries word from agent `a02ae87126a883f95`.
- By reading, not run: stale plugins are only left out of the dev catalog, and draw declares no plugin dependency, so describing `draw` alone should bring back the variant.
