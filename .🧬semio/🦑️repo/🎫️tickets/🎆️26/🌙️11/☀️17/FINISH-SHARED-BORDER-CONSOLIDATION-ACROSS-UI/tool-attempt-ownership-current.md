# Tool press ownership and settlement

A pending browser Tool tab press now stays attached to its issuing app, selected path and register generation. The dock uses the committed register when a press is refused, superseded or overtaken by a newer generation. Replaying a React effect leaves a live press pending. An earlier app's completion cannot settle a new app's press, even when both presses request the same tool. Returning from a pending press does not reopen the Tool category after the user browses away.

Tool tabs and their re-press handlers submit an explicit app instance. The action funnel uses a focused guest pane only when it belongs to that instance. The introduction applies its tool instructions to its own app register and reveals interactive pick steps when that app has focus.

## Verification

- All 87 tests across seven browser-side suites passed. Mounted tests cover refused and superseded presses, a refused clear of a moved leaf, generation advance, React effect replay, completion after switching apps, and continued browsing after success.
- The owner fixture covers matching, foreign, retired and explicitly absent guest panes. All five decisions matched SQLite.
- The tutorial test runs with two app instances sharing a controller and distinct registers.
- Eleven TypeScript sources transpiled with zero diagnostics.
- The repo typecheck and mounted WGPU checks remain unverified. The native lane is rebuilding Lowpoly dependencies. The preceding Puzzle retry failed at the concurrent glTF snapshot schema change, whose repair still requires integration verification.

## Sources

- [🪟️panel-reveal-and-tool-tabs/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🏗️dock-assembly/🪟️panel-reveal-and-tool-tabs/🟦️.ts)
- [🎓️override-anchors-and-introduction/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🏗️dock-assembly/🎓️override-anchors-and-introduction/🟦️.ts)
- [🏗️dock-assembly/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🏗️dock-assembly/🟦️.ts)
- [🧱️dock-model-and-persistence/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🏗️dock-assembly/🧱️dock-model-and-persistence/🟦️.ts)
- [🔶️brand/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📋️panel-hosting/🔶️brand/🟦️.tsx)
- [../🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🎯️dispatch-target-and-view-state/🧪️tests/../🟦️.ts)
- [🧪️tests/captured-program.test.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🎯️dispatch-target-and-view-state/🧪️tests/captured-program.test.ts)
- [🧪️tests/tool-attempt.test.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🏗️dock-assembly/🧪️tests/tool-attempt.test.ts)
- [🧪️tests/tool-introduction.test.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🏗️dock-assembly/🧪️tests/tool-introduction.test.ts)
- [🧪️tests/tool-owner.test.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🏗️dock-assembly/🧪️tests/tool-owner.test.ts)
- [🧪️tests/tool-dock-projection.test.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🏗️dock-assembly/🧪️tests/tool-dock-projection.test.ts)
- [Activation fixture](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🏗️dock-assembly/🧪️tests/tool-attempts.json)
- [App and guest pane fixture](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🎯️dispatch-target-and-view-state/🧪️tests/captured-tool-program.json)
- [Independent pane routing verification](verify-captured-tool-program.py)

