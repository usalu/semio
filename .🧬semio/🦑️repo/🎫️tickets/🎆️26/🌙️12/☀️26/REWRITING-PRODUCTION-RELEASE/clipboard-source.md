# Clipboard source recovery

The missing bilingual label file was recovered byte-for-byte from authenticated fleet peer g1-m06 through repo fleet mesh read, SHA-256 1153c80802572f5f1e866cb219bfa0fa509ea41d6e8c6e9cdf8c9f53a40c6a60. The two option IDs remain retained and system. Three focused prompt contract tests passed in run 20261230T194300815Z-55828-f9j8xr, covering English and German labels and cancellation, abort and supersession.

The separate command-funnel clipboard-choice.json fixture was missing locally and on g1-m06 and g1-m08. The authored tests describe ambiguous paste routing, but the live input funnel and authenticated g1-m06 copy do not invoke chooseClipboardSourceV1 or consume SYSTEM_PASTE_CHOICE_ARG. The capture side can produce needsSourceChoice and a media token, but the dispatcher has no matching source-selection route. A complete intended peer implementation was not found; no speculative dispatch change or reconstructed fixture was added. This remains a functional integration gap distinct from the repaired production import link.


## Authored integration

The input funnel now consumes the captured native paste once and asks the localized chooser with ownership cancellation. Retained selection dispatches the retained fragment; system selection routes captured text or files without rereading the clipboard. Dismissal performs no paste; stale document/window refuses, while focus changes retain the original owner. The new language-agnostic feature and neutral JSON fixture exercise retained, image, text, cancellation, stale document, closed and remounted window, focus change, and automatic stale dismissal. Nine cases failed before implementation because no chooser appeared (run 20261230T194544202Z-66159-rl155h); afterward all nine passed, and the complete 61-test command-funnel suite passed via the light Vitest runner. Existing bilingual prompt tests previously passed 3/3. No preference is persisted.
