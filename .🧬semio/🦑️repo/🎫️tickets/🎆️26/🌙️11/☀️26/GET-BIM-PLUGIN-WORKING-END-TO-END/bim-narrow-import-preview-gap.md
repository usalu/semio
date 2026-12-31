# Narrow import preview source review

The current candidate-pinned `narrow-accessibility` scenario already drives 390×844 in English and German, checks the Open File dialog and BIM radio, focus, Escape, semantic imported wall count, a named 3D surface and the Plan keyboard-wall flow. It has not yet been executed against the actual candidate, and these assertions do not establish screen-reader behavior.

The frozen candidate's `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧭️open-with/🟦️.tsx` renders a `UIDialog` with localized title/body, editor radiogroup, submit and cancel. Its request and view types carry filename, options and optional text; there is no preview payload, preview role, loading/error status or preview control. The reviewed frozen stages and named followups do not replace this file.

The picked-file call site `🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx` is replaced by followup `rff`; its actual staged object `b01d60dc79ef95ae9a12988b52dedb43c5e8f708ef31de5d6e06bc0c64490833` still calls the prompt with only `picked.name`, cancellation signal and editor options before `importInto`. It supplies no semantic preview.

A clean reviewed source change would add an owned, bounded and cancellable pre-selection preview contract and localized named region, status and keyboard-operable controls to the shell-owned flow, with schema and component tests. Then extend the existing `narrow-accessibility` scenario to assert that actual authored role/name/status, focus order and 390×844 visibility in both locales. A test must not invent a selector for markup the candidate does not contain. No candidate, enrolled suite or browser was changed in this review.
