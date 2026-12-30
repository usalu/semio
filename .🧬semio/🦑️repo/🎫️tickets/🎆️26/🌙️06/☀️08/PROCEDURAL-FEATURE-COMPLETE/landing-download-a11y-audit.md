# Landing download status audit

The card prefetch completion is visible but is not announced as completion. In `🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/⚛️site.tsx`, `Announce` at lines 40–47 puts a percentage in `role=status` only while `phase === loading`; on transition to `ready` it replaces that live-region text with an empty string. `EditorCard` at lines 141–145 separately displays the localized `labels.offline` text in a plain paragraph outside the live region. A keyboard user focusing Open can initiate prefetch, but a screen-reader user is not explicitly told that the download finished and is available offline. This is a source-level finding, not a claim about a particular screen reader.

Smallest next test: render a card with a subscribable fake download in loading state, transition it to ready, and assert its persistent status region changes from a localized percentage to the localized completion message for both English and German. Then reuse existing offline wording in that region, retaining the visible paragraph and throttled progress. The earlier preview fixture already covered keyboard interaction and German 390 px preview layout (`preview-interactivity.md`); it did not test this download state announcement. No browser, build, or source changes were made.


## Implemented

The persistent card status region now announces the editor name and existing localized cached or uncached result after progress, retaining the existing tenth-step progress wording. Stable state rerenders do not rewrite the region. A neutral four-case fixture tests both outcomes in English and German through the real UI and queue, with a mutation observer checking unrelated inspection does not repeat the DOM announcement. Existing visible status remains unchanged.

The focused test was red before the change (`20261227T083544809Z-5523-oy6xfe`). One existing broad text query was narrowed to the visible status after adding the intentional live-region text (`20261227T083601106Z-6218-c7w5n9`). The complete site UI suite passed 20/20 (`20261227T083616289Z-6778-tlxka8`). No queue or storage behavior changed; no Vite build or Chromium run was started.
