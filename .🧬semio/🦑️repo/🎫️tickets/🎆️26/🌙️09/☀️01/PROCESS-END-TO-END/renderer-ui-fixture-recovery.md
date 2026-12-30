# Renderer and UI fixture recovery

Source: broad import audit 20261228T145759578Z-97468-uc1wol. Authenticated fleet read; SHA-256 verified against returned bytes. Consumers compared byte-for-byte with the selected peer, immediately before exclusive creation.

- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🗂️WindowChrome/nested-scroll.json` — restored; g1-m21, SHA-256 `ac80e8ea9b316c702ea52ee2e385f8e041f5bf6dbe7ecdc3ecd7a219c3e85ce0`.
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖼️Panel/🧪️tests/🧩️component/open.json` — restored; g1-m21, SHA-256 `0a0934bffe8740fe04045b6f4cfc783e55f72d2d40d29750bc314a30dea46618`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧱️instance-layers/🧬️component-preview/🧪️tests/🔬️unit/nested-placement.json` — restored; g1-m15, SHA-256 `08a13688b6ca228e8a88f726219b1d6a8690e0a31881dff1aed6e26d165536cc`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🧫️fixtures/surface-stack.json` — restored; g1-m21, SHA-256 `181b2cc270a88f7968c37db46e6fd92874c240a48fae57855b30da899dbd228f`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/✏️TextEditor/🧪️tests/🧫️fixtures/📝️explicit-draft/🪟️windows.json` — restored; g1-m21, SHA-256 `4824d0c4887a48f20bb33f51ab4454a6856d4c96126676d548f7313c8e1ff355`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🧪️tests/🧭️navigator-camera/active-input.json` — restored; g1-m21, SHA-256 `7d8564f07219fc63ef8eb98213af018311bb843182d74a0da805de77a072f3ed`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🖼️media-clipboard/🧪️tests/clipboard-fallback.json` — restored; g1-m15, SHA-256 `c1b2622c2760ee5198cd3e59a28ebc71b2d126c0b1f310ac420ff6cdfe2e4d00`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎞️editor-feedback/feedback.json` — restored; g1-m21, SHA-256 `8c127f25f6795c44817880689015b0d46c8d106efe153ad522b82324fab3e5f1`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🍔️menu-bar/🔣️.json` — restored; g1-m15, SHA-256 `6ca5309f57e05878295a02a01ea03a6dc50c470801781386ad3c0eb86ab69748`.

Peer comparisons: m21 and m15 agree on Panel open and surface stack; m01 has different bytes. The Panel second consumer differs on m01, while the surface consumer matches all three. Editor feedback differs on m15, whose consumer also differs; m21 matches the local consumer. All selected peers match every audited local consumer. WindowChrome, nested placement, clipboard, and menu bar were present on one of the three checked peers; their selected consumers match.

Panel content-width `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖼️Panel/🧪️tests/🧩️component/content-width.json` — restored; g1-m11, SHA-256 `3d61420512177b49dd55a69eeee1c8d8d9a249fecfcfa29be4eb54b32b63e053`. Consumer matches local. Missing on m21, m15, m01, m02, m06, m07, m10, m12, m14, m16, m17, m18 and m20.

Validation: recovered payloads parse as JSON and match the peer SHA-256; exclusive creation preserves concurrent work. No build was started.

## Browser store fixture

- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧪️tests/🧫️fixtures/head-read.json` — restored from g1-m18, SHA-256 `b415ff9382ec81fb5864b4fe3977470b691a19b590473feaf0368b26619c56cd`. Its consumer matches local SHA-256 `b47465c5f2088e788476a5f6d717b7b9215ecae131e0b29df3717b7179806048`. The decoded payload parses as JSON and the created file was re-read and verified.
- g1-m01 has different fixture SHA-256 `7a301c5e55124fdf7e2fe9b44c251b17ef2d2ab289e4bc3d650bad05143b69f6` and a different consumer SHA-256 `e1a0d1889370f71e487454ae901d713b90393d9a9a3b0fff0e8f5b5c29016e61`. The fixture was missing on m21, m15, m11, m02, m06, m07, m10, m12, m14, m16, m17 and m20. No native build was started.

## Tree ownership fixture

- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧪️tests/🧫️fixtures/⌨️roving/ownership.json` — restored from g1-m11; SHA-256 `53f0434c1f756233ba4f5852ea6e0064a10653807c08a1575c3ff2f21b3708db`. Consumer `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧪️tests/ownership.test.tsx` matches peer SHA-256 `6ca4b04406c03a048ce9ab041a92addf6ef8634aed0108598baf9ec53398c952`. Payload is valid JSON and the created file was re-read and verified.
- g1-m21 has a different fixture SHA-256 `ded2a78905ad95624c7059ab9acc9e7b20d203566d31a7f106e20c1c573f339a` with the same consumer. Both appear compatible; m11 was selected for its additional Home and End vectors. Other checked peers lack the fixture.
- Independently checked outer-list ArrowUp, ArrowDown, Home and End expectations; repeated nested identifier, sweep, selection, interruptions, window target and disclosure fields match the consumer. No native build was started.

## Canvas presence export repair

`programPresenceToolV1` derives the active tool from shell-scoped tool registers in `ShellHost/layout-hotkeys/scope`. The canvas-presence registry has no active-tool publication or collection; only the TypeScript package mirror and the camera contract test referenced the removed functions. Removed those stale re-exports and the obsolete camera isolation assertion, adjusting its reported assertion count. All remaining camera checks were retained. The renderer canvas-presence unit suite exercises scoped tool registers and sibling isolation with a JSON fixture and lodash oracle. No peer source was needed. `repo test-file` was cancelled while awaiting capacity; a light Vitest run was attempted separately.

## Tree sweep JSDOM test

JSDOM lacked a native PointerEvent, so `fireEvent.pointerMove` and `pointerUp` discarded the supplied pointer ID. The test now dispatches mouse events with an explicit pointer ID, also checking that a different pointer cannot end the sweep. Production pointer ownership remains unchanged. The ticket Vitest configuration passed all 30 tests across three files (run `20261228T153427413Z-9581-wcpn44`).

## Paint2d image fixture recovery

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🧪️tests/🧫️fixtures/image-ledger-scale.json` — restored from g1-m18; SHA-256 `58cfdb5443c676b228e83d887182125f89d3a7aa5ee61b32cf45d8a75f52a712`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🧪️tests/🧫️fixtures/camera-wheel-handoff.json` — restored from g1-m18; SHA-256 `beec1fcd716e52234d61cfeac4c7595f6e3aea19839f5f01e5be3a3d47c8e458`.

The g1-m18 consumer matches local SHA-256 `5aaaf43e7780670cb41cbad35ff86a133e7d7e782e7630b2e8faa569b11077ee`. g1-m15 agrees on wheel handoff; g1-m21 has different fixture bytes and a different consumer. Other queried peers lack these fixtures. Parsed JSON and reread digests were verified. Independently checked increasing layer counts fit the two-byte upload representation, and both wheel counts and start/end pointer coordinates are within the surface with a negative wheel delta. No heavy build was run.

## Current byte file runtime leaf

Restored `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🛰️runtime-singletons/current-byte-files.ts` from authenticated g1-m21, SHA-256 `b1c0dc61612c83bd71d989adad2bca85e6a24216fbf14b7e8e873942fab34a70`. Twelve queried peers agree; g1-m11 and m12 lack it. Its type and capability exports match the current shell callers. The byte-reference direct dependency exists; a light Bun import resolved it and verified the runtime exports. No native build was started.

## Held press and surface owner fixtures

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎯️input-ledger/🧪️tests/✋️held-press/snapshot-abort.json` — restored from g1-m18, SHA-256 `7b2814a19d22c7035f4c1e8d2ef6ab9145a100c6212b269f9336f3ae26daadee`; matching consumer SHA-256 `449cca3209c3c95eb7d81866c35c965f2d90b65eb9dc5031fa5f096d63c564dc`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/📍️surface-point/🧪️tests/owners.json` — restored from g1-m21, SHA-256 `27406250fd42f6dee2bd139eb2e5e9b1742e2919cafa927fa9b96c654587ec56`; matching consumer SHA-256 `ff38a7a3e6ad20b58645dd4c009b19496c35b8c7bf17ed09dae84f9fa22ef4e4`.

Both payloads parsed as JSON and written bytes rechecked. The other queried live peers lacked each selected fixture; fleet history was unnecessary. No native build was started.

## Canvas pixel ratio helper

Restored the missing `watchCanvasPixelRatio` suffix in `Canvas2dHost/📏️backing-store/🟦️.ts` from g1-m21; m15, m01 and m18 have identical source and current Paint2dHost consumer. Local preimage was the exact source prefix; resulting SHA-256 `a264e38d4e1924483bce94b62bf48d4b25162a4ba5f4c38be19cf10f48ec13bc`. Light Bun checks passed rearming on ratio change, ignoring stale callbacks, cleanup and null view; the actual Paint2dHost module imported successfully. No native build was started.

## ZIP negotiation and 3D catalogue fixtures

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📨️program-invocation/🧪️tests/retained-zip-negotiation.json` — restored from g1-m21; SHA-256 `8a877f663ca25b999accddc192a2f86712b470a19c7ef73ce5ea0fc9e34eb3c5`, matching consumer SHA-256 `46c114d9e6ff16a4fa320949f45eb9bd984245631ffcc5b26340fbddbfa34082`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🟠️catalogue-drop/ownership.json` — restored from g1-m21; SHA-256 `bfbf0277ea830578dc77cbb9a06246eb36c4c6402b8d682a5011f72ea197f7f9`, matching consumer SHA-256 `19460ead76908237178b664b83644f64763cf53d8e7b85df8dc478db662c3d12`.

ZIP fixture agrees on m21, m15, m01 and multiple peers, with current consumer. Catalogue fixture differs on m15 (SHA-256 `45372bed4bfd5af164d98c47bc5fb1e515da4566555e44eb1c1230fb671992e6`) with the same consumer; both encode equivalent ownership expectations with different test inputs. Selected m21 alongside matching test. Both parse as JSON and re-read SHA matches. No native build was started.

## Portable cancellation and Paint2d space tools fixtures

- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/📦️portable/🌐️browser/🧪️tests/cancellation.json` — restored from g1-m01, SHA-256 `eacc97bc5b514c1405721f26c621991458fdf74ef1cf5b08ca4b2309e06b4e24`; matching consumer SHA-256 `a7754efacf5045314d70e3cfa5a59a53f624cf07ea9c2a224882a5b11246bd19`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🧪️tests/🧫️fixtures/⌨️space-tools/🔣️.json` — restored from g1-m15, SHA-256 `c121c3d8e2e43b82f6d035d5aa4cd5f3e4a5aa7ceecd197fc077da34b0eb92be`; matching consumer SHA-256 `c22c4a754c74797968a929a7d57ba61c260c884e68e2bcc29c06d1cc78384e5a`.

Cancellation m18 has a different deadline (100 ms versus selected m01 500 ms) with identical consumer; 500 ms offers more scheduling tolerance. Space-tools m15 and m18 agree; m21 differs and has a different consumer. Payloads parse as JSON and re-read SHA matches. No build was started.

## Store publication receipt tests

Restored from g1-m01 `🏪️store/👷️worker/🧷️actor-reservation/📤️turn-effects/🧪️tests/publication-receipts.test.ts` (SHA-256 `5b239ba738b9d8d54680d21d54697616e2696854de3553a509e0a644f283e021`) and `publication-receipts.json` (SHA-256 `a7beaec24660458ba1571d29e05508bf941bd4ca9b4395b187ce0629224af433`). Both created exclusively and rechecked. The Bun suite covers posted ordering, identity mismatch, rejection, expiry and close, with SQLite oracle. The browser agent owns the source integration and test execution.

## Spawned program owner runtime

Restored `🐚️Shell/🗃️state-shapes/program-owner.ts` from g1-m21, SHA-256 `a4c713bb9d2bc46f70bbb15635153d887b901dbb9c5c3c13dbe8458f4739c1ca`; m15 and m01 agree and all match the live spawned-program consumer. Bun imported spawned-program successfully (run `20261228T173455156Z-67565-v6nf7y`). Full ShellHost import (run `20261228T173455156Z-67566-vwpzye`) then found missing `🏛️ShellHost/🪟️spawned-program/interaction-target.ts` referenced by shell-core-state. No native build was started.

Restored `🏛️ShellHost/🪟️spawned-program/interaction-target.ts` from g1-m21, SHA-256 `d27f00f048566c60970848e304e73362b51000e7fde67f06c0612e61038e1b68`; m15 and m01 agree and all match current shell-core-state. Its direct program-owner dependency exists. Full ShellHost Bun import run `20261228T173553825Z-70354-ps17yw` next found missing `🏛️ShellHost/🛫️spawned-session/🟢️request-service-operation/publication.ts` from shell-actions.

Restored `🏛️ShellHost/🛫️spawned-session/🟢️request-service-operation/publication.ts` exclusively from g1-m21, SHA-256 `56a8576855ab367b26567ee9a7ea43cd04257b564816cd36641ed6eb5fa28393`. m15 and m01 agree and all match the live shell-actions consumer; the direct type dependency exists. Complete ShellHost Bun import passed in run `20261228T173822735Z-77302-ob6o8y`. No native build was started.

## Manifest, store and renderer test fixtures

- `🧰️framework/🔨️modules/🛂️manifest/🪛️utilities/🌅️initial/🧪️tests/🧫️fixtures/🤝️mode-shared.json` — restored from g1-m11, SHA-256 `97c1ca8b44901badc8e46325a8cddd579887499d9b3da4d488632f7aa6a0e403`; matching consumer SHA-256 `5514671f4b0887ac63543fa77257808a4c4225e6ed9f128b64f1faaed82a47b6`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧪️tests/🗄️folder-hub-durability/retirement.json` — restored from g1-m18, SHA-256 `c7970bf2cb92a2d752839edc5f74c83f57bfe1d8635135845270208c32b15f40`; matching consumer SHA-256 `7cfb25785cc7a39fd7de11ee5515b3018cf7e710b3210e0fa524a1a652c85c24`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🧪️tests/🧫️fixtures/canvas-pointer-owner.json` — restored from g1-m21, SHA-256 `85a5d2edc3e4071336fe5e3c93b7f5e1e5106c49aa3694fef6a1a33cf225d759`; matching consumer SHA-256 `70075e7b51d7ec644a415db6b8341041f27b11bbc4c551a0c754babfb5a6788c`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🧪️tests/🧫️fixtures/render-progress-replay.json` — restored from g1-m21, SHA-256 `eca7c8c326ccd3e567885eefddd43e41f025cbde0e5caf6a4a96cbbfcfc77a2a`; matching consumer SHA-256 `70075e7b51d7ec644a415db6b8341041f27b11bbc4c551a0c754babfb5a6788c`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧭️command-funnel/program-lifetime.json` — restored from g1-m21, SHA-256 `73faddbc457a7df726472bb45206b27313b87e4465ec97953f96fc64bf96b8d7`; matching consumer SHA-256 `814fd8789ef74238a1720d474a7339abab9f66ba376bed16087e43a8a6d4f399`.

Manifest fixture agrees m11/m18; the three selected renderer fixtures agree m21/m15/m01. Retirement m18 matches the live consumer; m01 differs in fixture and consumer. Paint2d fixtures on m18 differ despite matching consumer. All parse as JSON and re-read SHA matches.

The focused mode-shared Bun test passed one test and eight assertions (run `20261228T174046756Z-84115-ixgo7k`). Other suites were not run in this pass.

## Paint2d navigator-camera repair

`🖌️Paint2dHost/🟦️.tsx` lacked pointer ownership, lost-capture handling and render-progress memoization present on g1-m21/m15/m01 (peer host SHA-256 `b2b4c20cff70e340a7863f0747db754aa89e64d619587641e2259912d78befcf`), whose navigator-camera test and held-press source match live. Restored those changes while preserving the live gestureRoot integration. `🛠️ShellHelpers/🎛️surface-controls/🟦️.ts` and `🛠️ShellHelpers/🫥️pending-picture/🟦️.tsx` were missing the peer `data-surface-control` marker, so capture intercepted Cancel; restored markers without replacing unrelated live code. Original combined run `20261228T174242003Z-89312-yu3vty` had seven navigator failures; focused ticket Vitest run `20261228T174544589Z-98263-90kphd` passed all 38 tests. No native build was started.

## World3d owner closure

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⌨️editor-input/menu.ts` — restored from g1-m21, SHA-256 `564586c52d23be735dd106074b8576c4ee108a505314a32603a3d43547306442`, matching direct consumer SHA-256 `a89c2df34622b4ffe6136bf8d74c80b44e744be489ecf3a94c35e9d71518e220`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🖼️last-picture/opening-progress.tsx` — restored from g1-m21, SHA-256 `ea6c2d0410756994a6729135ac4767cb5ee7c68ef17049bb269e298a83f2d22d`, matching direct consumer SHA-256 `ff9ae0a6edb28db97bcddb1d854fa36dafac9d0b33391b5d8c25f8129c53f189`.

The m01 candidates differ; opening-progress consumer also differs on m01. Menu m21 matches five of six audited consumers including World3dHost; tree-menu differs in unrelated ownership and menu-flow implementation but imports the same shared key function. No snapshot was changed.

World3dHost Bun import `20261228T181722937Z-81302-3qwjrk` then found missing `🛠️ShellHelpers/🌳️tree-windows/history-shortcuts.ts`. m21 SHA `5ccda75436c4e2b1ae0642c446db281a1d87bcdd620b8cc365d6d82f837b15ee`, m01 SHA `cdfee846440a9f044c35ad25d96ca49a4968f898536bf8539ea8c195d341a9bb`. Both have matching tree-windows caller, matching display-views and window-scope provider, and differing node-tree consumer. The implementations differ materially in action version, binding selection and chord overrides; neither was selected pending coordination.

History-shortcuts selection: g1-m21 uses the canonical `effectiveChordsV1` resolver and the first activate binding, consistent with current history-key-route assertions and retained routing. The UI action contract is versioned and dispatch distinguishes v1 from later versions, so the restored m21 implementation adds an explicit `action.version === 1` guard. Result SHA-256 `f91f9c2cf704ae66425c2e64d67b37dd16871d61402d07c152f16fdaec4ea722`. New language-neutral `history-owner-vectors.json`, Ajv-validated `history-owner.test.ts` and `history-focus-vitest.config.mjs` cover owner/version; existing history-key-route covers chord normalization and clear. Combined focused run `20261228T182312384Z-98494-rfnzug` passed 37 tests.

Restored `markRetirementV1` as exact g1-m01 suffix to `🔌️PluginRuntime/🧺️handle-ui-intake/🔍️retirement-trace/🟦️.ts`; SHA-256 `603bf964aa7e4534681d88118d93ac9641fe2eceabdc780a41512c24df18891f`. Both current callers match that peer. World3dHost direct Bun import passed in run `20261228T182215101Z-95641-llxeal`.
