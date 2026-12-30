# Raster page reconciliation — 2026-12-28

`page-fixes-for-live-2026-12-28.patch`: every substantive added line was present in check, bundle, and live before this work. The separate `ae26-notices-2026-12-28.patch` and `a3df-notices-2026-12-28.patch` carry later changes.

The bundle now has check’s placeholder, transfer share (arrived), moving indeterminate progress, top-centre rendering status, localized fault handling, notice schema additions, pending-picture tests and space-pan. The reviewed check-to-bundle differences were transferred for the following paths. The original bundle source was re-read immediately before writing; compiled and packed artifacts and caches were untouched.

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📡️operation-subscriptions/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎚️shell-model/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🏁️operation-settle/📥️handoff/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧯️fault-boundary/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/📬️typed-result/fault-notices.test.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🧪️tests/🫥️pending-import/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🫥️pending-import/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🗯️fault-sentences/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🗯️fault-sentences/🧪️tests/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🫥️pending-picture/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🫥️pending-picture/🧪️tests/🟦️.ts`
- `🧰️framework/🔨️modules/🎠️kernel/🧪️tests/🧫️fixtures/🧫️framework-notices/🔣️.json`
- `🧰️framework/🔨️modules/🎠️kernel/🧬️schema/🔣️framework-notices/🔣️.json`
- `🧰️framework/🔨️modules/🖱️ui/🎨️styling/🖌️ui/🎨️.css`

Parity exceptions at bundle reconciliation: CSS kept bundle-only form accessibility rules as well as the new progress block. The earlier conclusion that `app.example.unreadable` was an unnamed fault was incorrect: the named table routes it to the friendly sentence. Live execution confirmed that result and the assertion was restored in all three trees. Existing space-pan input handler and fixtures already matched check.

Pending-picture `drop` closes ImageBitmap and a delayed decode closes its image when stale. The handover does not identify a separate close-leak patch; full document close leak resolution is not established by this inspection. The older `import-visibility` patch diverges substantially in all trees and should not be replayed wholesale.

Validation: focused `repo test-file` was requested for bundle pending import, space pan, pending picture, fault sentences, and fault notices. The call remained in preparation without a result and was cancelled; no pass is claimed. Browser gate is separate and runs against the prior packed artifacts.

## Live reconciliation

The reviewed progress, pending-picture, fault localization and Space-pan hunks were applied to live, preserving the newer accessibility CSS. A rejected file now reaches the fit guard before a placeholder is created in both live and bundle. The placeholder test covers visible progress and retirement, but no direct mounted regression for the rejected-file guard was established.

Live Bun checks: fault notices 28 passed, pending-picture 8 passed, fault-sentence coverage 2 passed after correcting the test's root path. The ticket's `page-focused.vitest.config.ts` runs the mounted Space-pan and pending-import tests: 3 files, 10 passed. jsdom reports canvas-not-implemented warnings; this is not a real canvas rendering test. The separate check run could not resolve `ajv`; bundle's repo launcher rejected its registry handoff. No result is claimed for either tree. The previously attempted repo test-file and typecheck calls stalled in preparation and were cancelled.

## Import cancellation ownership

The dispatched operation task now owns its abort listener in live and bundle. An already-aborted or subsequently aborted signal requests cancellation as soon as the operation is admitted; terminal events, completion, owner retirement and explicit end remove the listener and subscriptions. The file-open path explicitly ends that task on settlement, timeout or dispatch failure, including when a new attempt follows an overtaken import. Live and bundle each pass nine Bun cases for abort timing, early completion, settlement, retirement and failed subscription. The live file-open Vitest test passes cancellation after admission and checks listener removal at settlement. Typecheck remained in preparation and was cancelled without a result.
