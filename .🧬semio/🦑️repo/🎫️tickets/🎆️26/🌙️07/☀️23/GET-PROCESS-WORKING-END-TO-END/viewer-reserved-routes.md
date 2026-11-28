# Viewer reserved routes (Copy, Export Document) and the role switch after a refused turn

## Root cause

1. Copy: the viewer trait default `build_reserved_tool_job` refuses every reserved route with `UnsupportedOwner: registered reserved viewer route lacks its original producer`. `EditorApp` serves `copy`, `cut`, `paste` and natural-file import itself (`EditorClipboardWork`), so no editor re-implements them; `ViewerApp` forwarded straight to the viewer trait, so every read-only viewer would have had to. No viewer in `✏️s/🔌️plugins/*` overrides `build_reserved_tool_job` (grep), so the decision belongs in the framework, not in the process viewer.
2. Export Document: not a reserved tool route. It is `produce_media` (`artifact:out` / natural file), which never reaches `build_reserved_tool_job`. The browser failure (`shell.documentTransfer.export-failed`, same message) was a consequence of (3), not an independent defect.
3. Role switch wedge: the actor Source latched `#nativeRefusal` (`🔨️modules/🎭️actor/🎟️retained-turn/🟦️.ts:81`, `holdNativeRefusal`) after the refused copy turn, so every later crossing threw `source-not-ready`/the held refusal (Export, role switch). `holdNativeRefusal` itself is correct (a trapped Source must stay latched); the defect was the poll catch in `component-bridge-source/🟦️.ts` treating a fully receipted `semantic` refusal like a trap. Fixed there (`typed` now includes `refusal.tag === "semantic"`), so a typed refusal fails its own action only.

## Fix (framework, once for all viewers)

- `📖️viewer-app/🦀️.rs`: `ViewerApp::build_reserved_tool_job` admits `copy` with an `Action` input to `ViewerClipboardWork` (new, in `📋️clipboard/🦀️.rs`) before consulting the viewer.
- `👁️artifact-viewer-trait/🦀️.rs`: read-only hooks `clipboard_media_type()` (default `None` -> copy completes with the empty emission, no error) and `copy_fragment(..)` (default `EmptySelection`).
- `📋️clipboard/🦀️.rs`: `viewer_copy_emit`, `ViewerClipboardWork`; never emits a document mutation.
- The process viewer declares no clipboard media type, so its Copy now succeeds as a benign no-op; a real fragment is a viewer-local `copy_fragment` later.
- TS: `🌉️component-bridge-source/🟦️.ts` semantic refusal not latched (guest fault check added alongside).

Items 1 and the bridge change were already present in the tree (other agents, 15:00-18:02, after the 11:14 browser run that produced the failure); this ticket step verified them with laws and corrected the TS law.

## Laws

- Rust `viewer_copy_settles_and_a_refused_turn_does_not_wedge_the_next` (`🧪️tests/🧬️mutation-fixtures-surface/🎫️controller-and-envelope-laws/🦀️.rs`, fixture hooks in `🪟️editor-and-viewer-fixtures/🦀️.rs`): twice, a viewer `cut` is refused (`viewer.read-only`), then `copy` is admitted, settled via the reserved admission and yields exactly one `ClipboardWrite`, no mutation.
- TS `lets a fully receipted semantic refusal fail its own action without latching the Source ...` (`🧪️tests/🧬️component-codec-reply/🟦️.ts`): the law over-asserted (a plain-Error sentinel on the second poll legitimately latches the Source, so `outstanding === false` and `closeOriginal` could never hold). Second poll now repeats the typed semantic refusal; fixture field `expectedLaterCall` dropped from `🚫️semantic-refusal.json`.

## Evidence

- vitest (`🎭️actor-transport/🟦️.ts`, `-t "semantic refusal|native poll refusal|latching"`): exit 0, 3 passed (native poll refusal stays held, work-overrun not latched, semantic refusal not latched and actor closes). Output: `🗑️generated/codec-reply-vitest.txt`.
- cargo: see the section below.
- cargo (`viewer-reserved-go.sh`, `-p semio-plugin-surface-fixture --lib viewer_`, shared target dir, `-j 2`, via `repo capacity run --memory=2500 --cpu=2`): exit 0 (`🗑️generated/fb-vr.done`), 7 passed including `viewer_copy_settles_and_a_refused_turn_does_not_wedge_the_next` and `viewer_rejects_every_contract_mutating_verb`.
- Not covered natively: Export Document through a viewer (media path `produce_media`, not a reserved route; the media export laws in `🧪️tests/🔬️app-artifact-media-export-credit` already exercise it); the coordinator's browser rerun of `gen-actions-viewer.py` (needs hub wasm rebuild) is the end-to-end confirmation.
