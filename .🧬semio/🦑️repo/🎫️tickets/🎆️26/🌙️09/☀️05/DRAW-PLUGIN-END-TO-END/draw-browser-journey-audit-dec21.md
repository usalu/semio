# Draw Browser Journey Audit (post-paste steps)

Read-only audit of `✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs` and `viewer-journey-26.mjs` after the paste step.

## Probable mismatches
1. `ui.utilities.group.sync` clicked in `🟦️.mjs:130` and `viewer-journey-26.mjs:104`; the producer builds `${id}.group.${entry.id}` under `ui.utilities.<windowId>` (`UtilityTree/🟦️.tsx:367`). Only clicked when `framework.sync.folder` is hidden.
2. Command form ids in `🎛️commands.mjs:16,21` (`command-<prefix>exportDocument-execute`, `command.<prefix>exportDocument.arg.format.input`); the only Rust producer found (`panel-records/🦀️.rs:40`) emits `command.<key>.arg.<id>` with no `.input`; no `-execute` producer found in Rust (React producer unverified).
3. `🎛️commands.test.ts:9` uses the old unprefixed command key vs fixture prefix `app.draw.s.draw.drawing@1/*#editor.` (`🔣️.json:93`).
4. `artifactPanelAddRow` "Add Path"/"Pfad hinzufügen" (`🔣️.json:86-91`) declared nowhere; asserted count 0, so vacuous.

## Verified present
exportDocument (manifest :380, PDF option), shapeRect, Drawing group, drawing-composite, engagement status/toggle, en/de labels (Blank Drawing, Demo, Inspection, Path, Viewer, Editor, Attach, Saved), sync ids, 10 catalogue kinds, `semioOsReady` beacon, history/sync data attributes.

## Invocation
- Playground: `repo ./📜️script.ts dev playground draw react prototype --source-cut` (port 6064 in launch config).
- Acceptance: `repo run @semio-tech/draw-js:browser-acceptance -- --serve http://127.0.0.1:6064/ --locale en|de --output <fresh dir>`.
- Viewer: `viewer-journey-26.mjs <origin> <locale> <output> <componentSha256> '<core JSON>'` via `attest-draw-journeys-26.ts`, from repo root.
- Playwright 1.64.1 resolves from `✏️s/node_modules`; Chromium from `PLAYWRIGHT_BROWSERS_PATH` (repo cache `tools/ms-playwright`, provisioned by `workspace:deps-browsers`).
