# ISO symbolic draft readiness

An exact per-route Base run passed the German symbolic save/report/clear flow; English timed out waiting for the Save button to become enabled. This does not identify which text editor presentation or readiness state produced that one failure.

The shared `fillNormDraft` treats IDs ending in `.textbox` as the WASM editor: focus, select all and dispatch paste. The input sink is rendered before readiness and is disabled until `editorReady`; its paste handler prevents default and returns without editing if its session reference is absent. The caller only waits for visibility, which does not establish that the WASM session exists. The fallback `.editor` is a lazy Textarea; its local edit is passed to the draft on blur, which is why the helper's Tab matters there.

A narrow next test should wait for the WASM sink to be enabled and its enclosing `data-text-editor-ready=true`, then perform the existing select/paste and wait for exact resulting text plus host `data-dirty=true` before Save. For fallback, keep fill and blur/Tab and assert the committed value and dirty state. This is a concrete readiness requirement, not a reason to synthesize a draft or bypass the save. The host can replace one editor presentation with another, so re-resolve the locator after any remount and avoid inspecting a stale element.

Readiness is not yet a complete production synchronization proof: `onSessionReady` sets the session reference and readiness state, while the initial scene sync is driven by an effect on session epoch. The exact ordering around a fast paste should be diagnosed with a controlled session/DOM fixture or a short same-origin replay. On failure record the editor ID, ready/disabled state, textarea value, `data-dirty`, focused element, and whether the surface remounted. If an enabled input still loses an edit after the exact value and dirty checks, trace the delivered outbox and scene sync before changing production. The previous fallback probe established dirty on Tab in its tested case; it does not prove this English failure used that path.

Read-only source evidence: `20261212T161351851Z-3246-kudk9x`, `20261212T161403296Z-5282-jvod7c`, `20261212T161410784Z-6391-zwf204`, `20261212T161428571Z-9429-3www74`, and `20261212T161442035Z-11669-jpt676`. No source changes, live host or browser launch.


## Test helper guard

The test-only helper now waits for an enabled WASM textarea inside a visible `data-text-editor-ready=true` ancestor before the existing focus/select/paste. The fallback fill and Tab are unchanged, and the helper does not require dirty state for an unchanged draft. The mock ordering test failed before the guard and passed afterward (`20261212T161542247Z-22227-dpro79`, `20261212T161559795Z-25264-ghn7dv`); its language-neutral sequence fixture covers both paths. Independent JSDOM checked the XPath rejects disabled and unready controls and accepts the ready control in `20261212T161612415Z-27476-nvg9gt`. This does not establish a hosted pass or rule out the separate scene-sync race.
