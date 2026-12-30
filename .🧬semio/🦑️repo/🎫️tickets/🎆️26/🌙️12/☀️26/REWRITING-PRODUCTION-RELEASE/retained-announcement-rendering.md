# Retained announcement rendering

The existing text `dataAttributes.visuallyHidden = "true"` opts into visually hidden presentation in the React text renderer. The announcement opts in from its initial mount; the retained key and scrub-only value are unchanged. Ordinary text remains visible. The stable product key still identifies the node in the release smoke test and is no longer a shared stylesheet selector.

The native wgpu tree retains the attributes and projects text independently for accessibility, but mounted layout always classifies text as measured `LayoutNodeKind::Text`, and retained paint emits its text. There is no existing out-of-flow text mode. Suppressing paint alone leaves layout space; removing the node from layout risks losing its accessibility projection. Native therefore still displays the duplicate readout. A complete native implementation needs a generic out-of-flow layout and paint semantic and tests confirming accessible projection and focus; no product-specific native exception was added.

## Receipts

- Focused Vitest regression first failed on the missing `sr-only` opt-in: run 20261227T033253231Z-99899-xcnwhi. After implementation it passed: run 20261227T033336771Z-25583-hnzsta (one passed, 92 skipped). The test checks aria-query's live values, stable React DOM identity, text update, opt-in and ordinary text.
- Cached Playwright Chromium with Tailwind's independently compiled `sr-only` utility passed: run 20261227T033744991Z-66814-x82cbn. Its neutral DOM harness checks one-pixel absolute layout, normal text visibility, initial polite accessibility tree, exposed updated text, node identity and button focus. This checks browser semantics separately; it does not mount React or exercise an actual Rewriting scrub.
- A Vite harness intended to mount the real TextView did not produce a browser result: run 20261227T033650737Z-36813-xfyrbu timed out, and Vite run 20261227T033644548Z-33696-rxjpzd was stopped after its memory guard reported 4.8 GB. The focused React test and independent browser oracle above are separate checks.
- No Rust build or native test was run for these changes. The existing release smoke retains its product-key locator at `✏️s/🧑‍💻dev/🎭️variants/♻️rewriting/🧪️tests/🌐️release/🟦️.ts:263`; a fresh candidate and screen-reader speech remain unverified.
