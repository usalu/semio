# Layout Paste original receiving recovery

## Browser evidence

The HMR-off Chromium run verified that Copy replaced the previous fragment. Its first Paste added no frame. The first relevant console error was `UnsupportedOwner: original receiving frame requires its original recovery loan`, followed by the same authority refusal during refresh. This check used sealed WASM source `56be01b39975`. The Store source files at the refusal matched that cut.

The separate clipboard window journey copied correctly and timed out waiting for a Window Options page publication before Paste. Its revised driver reports the exact owner and both page values on failure and uses the same bounded publication wait as the main window journey.

## Store routing

Normal edit completion enters `CloseEdit` after asking the edit owner to begin closing, even though the outer preparation is still active. The original plan-close frame can remain resident at that stage. The parent had restricted its recovery predicate, demand and resume path to outer retirement. Normal `CloseEdit` now participates in the same original receiving recovery route. The existing grant and loan remain the authority for resuming the frame.

This closes a source-proven route to the observed refusal. The browser receipt did not name the exact frame phase, so the Paste fix needs a new published run. The audit also identified a separate publication-level ordinary quote path that needs inspection if the refusal recurs.

## Checks and queues

- Pin-matched Rust 2021 syntax parsing passed for the Store route and phase test. Five neutral phase vectors passed Ajv.
- The native fixture stalls a real original close callback after a successful typed edit, resumes the same loan, and compares document and inverse against the unstalled path. The managed `mutation_apply_recovers_original_plan_close_after_success` check has started.
- Republish run `20261206T114716776Z-20811-e2pgyu` waits for the current browser verification plan to finish using the old publication. It will seal current source, build and verify it through the normal repo path, then run clipboard, Editor, Viewer and linked-asset acceptance against that exact generation.

[Store ownership audit](paste-original-recovery-audit.md)
