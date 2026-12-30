# Host consistency of the capture f58975f9e9af

Faults where a captured host file is newer than a file it uses. Checked: the 1899 modules the site bundles, with patches over build input over capture, compared with the same walk over the live tree.

| Fault | File (under `🏛️ShellHost` unless named) | Fix | Patch |
|---|---|---|---|
| `core.setExampleLoadingProgram` is not a function (startup crash) | `📋️panel-hosting/🔶️brand` uses `🗄️shell-uri-documents`, `🟠️close-document` | live's state, readable gate and pass-through | 12 |
| `windowHostEventHandlersV1` called without `gestureMayBeOpen` (throws on window blur) | `📋️panel-hosting/🟠️mode-windows` | live's gate | 13 |
| `reportDroppedHostEffectsV1` called with 3 of 4 arguments (throws when effects are dropped); `answeredSeq` not passed | `⚡️host-effects` | live's call | 14 |
| `setPayloadTransferPaused` not passed (throws on pause) | `✅️check-in-sync` | passed on | 15 |
| `buildDispatchViewState` without `treeWindowSchedulerRef` (throws on dispatch) | `🖱️shell-actions/🧭️input-funnel` | passed on | 16 |
| `maximumDurationMs` no longer in the policy (export never times out) | `🌉️agent-artifact-route/📖️guest-calls` | live's stall deadline | 17 |
| section argument that no helper accepts | `🌐️World3dHost` marquee, gumball and pointer modules | newer argument dropped; picking does not yet respect a section cut | 18 |

Earlier: missing re-export of the tool run start, patch 11.

## Type check

| Class | Before | After |
|---|---|---|
| All diagnostics | 204 | 178 |
| Also present in the live tree (not capture skew) | 153 | 153 |
| Capture only, breaking | 26 | 0 |
| Capture only, harmless typing | 25 | 25 |

Harmless: `string | undefined` locale (the site always sets a language), `""` locale with an English fallback, type-only import `AppCatalogueConversion`, optional `conversions` and `guests`, excess `toolRunPanelNode`, stale i18n key types for `others`.

Engine sessions: the node graph method list and the hand-written session types ask for nothing the built engines lack (except optional members).

## Rerun

`repo capacity run --memory=2300 -- node --max-old-space-size=2200 host-consistency.ts capture <out.json>` (and `live`), then `python3 -I host-consistency-split.py <folder with check-capture.json and check-live.json>`; `host-consistency-sessions.mjs` and `host-consistency-wasm.py` for the engines; `node shell-release-test.ts`; `./host-consistency-boot.sh` for the 2D editor.

## Browser, 2D editor

No page errors. The shell and the flow graph appear, but nothing is computed: the components refuse `original latch backing must be admitted before mutation` repeatedly and the procedural guest then panics with `shared original alias must retire or transfer`. Both are raised in Rust sources that are identical in capture and live, so no host patch addresses them.
