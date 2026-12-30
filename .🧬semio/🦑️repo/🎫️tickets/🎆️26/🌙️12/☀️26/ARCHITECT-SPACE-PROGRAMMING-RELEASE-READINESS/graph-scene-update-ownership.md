# Graph scene update ownership

The held Graphite engine `f58975f9e9af` trapped in `GraphSession.syncFromScenePack` when the example grew from two nodes to three. A fresh session displayed the same revised scene. The browser only reported a WebAssembly `unreachable` trap with no native panic stack. The retained prototype shell can recreate the session, but this evidence does not establish the old trap's cause.

In current source, replacing the whole DAG on a changed scene signature also dropped its admitted icon paint cache. That cache requires terminal retirement after admission. The NodeGraph boundary now calls the existing DAG replacement operation that moves the original icon paint cache to the rebuilt DAG before the previous host drops. It keeps the existing camera, selection, theme and pointer rules of the scene update. A language-neutral fixture exercises two edits through packed scene input and a native regression checks the original SVG paint identity, the selected node, theme and viewport on each revision.

The live Catalogue paths already resolve their register/report targets as borrowed window IDs. The older proof capture has its own scoped `ViewModel` fix because its retained command API differs. The live catalogue can display authored template actions, so the proof's dead-entry removal was kept in the proof capture.

Native renderer test routing and formatting were queued at this checkpoint. The authored source change does not establish that the previously held Graphite binary's browser trap is resolved.

## Frame acknowledgement and install refusal

The graph presentation proxy now clears the former canvas acknowledgement on packed and JSON scene mutations. A renderer frame must acknowledge the new scene before restoring the marker. The focused Bun regression failed before that change (`20261228T024732872Z-43832-7uwx9p`) and passed after it (4 tests, 45 assertions, `20261228T024747411Z-44600-h6p4fc`).

The production browser gate now reopens an existing document, adds one space, requires one new graph outline node, and observes an invalidation and replacement frame on the same canvas. The managed installer verified the extended gate in real Chromium before and after installing into a synthetic checkout (`20261228T024816230Z-45845-d2u6zf`). Its deliberate graph-update failure refused installation and preserved every file in that fixture checkout (`20261228T024816248Z-45846-ql4ifx`). These checks verify the delivery gate, while the actual compiled renderer remains pending.

The repository test router selected the exact renderer unit suite (`20261228T023656308Z-11947-8y9lpw`). Native formatting timed out waiting for an admitted tool grant (`20261228T023516620Z-13369-hzcffd`). Focused native Cargo run `20261228T023834807Z-18447-8zzow4` populated the governed shared registry with the 709 locked crates and is waiting for compiler admission.

## Reproduction against the runnable proof

Chrome reproduced the historical renderer trap when a Catalogue add grew the real Graph outline from two spaces to three (`20261228T025937898Z-74208-3szgui`). The recovered outline still showed all three. Test-only interception captured the original packed scene calls and the full WebAssembly stack (`20261228T030132743Z-78624-qi255q`). Replaying those exact calls in an independent GraphSession did not trap, including a replay with an attached canvas (`20261228T030208494Z-79985-r25fmg`) and a replay requesting label overlays (`20261228T030441928Z-85267-kihktb`). The original stack identifies the trap at WebAssembly address `0x8b7ff1` in function 32218. The bundled engine has no function names section (`20261228T030008073Z-75613-2ypial`), and the presence of the icon-retirement panic string does not identify which panic executed. The complete historical cause remains unverified. No artifact bytes were changed for delivery.
