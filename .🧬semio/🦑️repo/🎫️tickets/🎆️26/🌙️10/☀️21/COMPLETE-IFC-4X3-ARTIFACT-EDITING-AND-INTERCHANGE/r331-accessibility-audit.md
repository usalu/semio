# r331 selected-body accessibility audit

Candidate manifest SHA-256: `b349ce7226b841930f8360630bdf77a6c873cc3bc87c0ab97b309d98b8cc452f`. Chromium, 320 × 900 viewport, IFC4 English and IFC2X3 German. The probe is `r331-accessibility.ts`; set `IFC_POC_TEST_DIR`, `IFC_POC_TEST_MANIFEST`, and `IFC_EXPECT_FOCUS=1` to enforce the expected focus target.

- Focusing the selected-body button and pressing Enter loads the preview. Initial accessible names are “Load selected body” and “Ausgewählten Körper laden”; after editing the name, they become “Reload selected body” and “Ausgewählten Körper neu laden”.
- On initial load and edited-revision reload, completion hides the focused button and focus falls to BODY. The next Tab lands on wireframe, away from the newly enabled fit-selection action. The polite status announces completion; the fit action has English and German names and fits the viewport. This focus loss merits correction.
- Axe WCAG 2 A/AA and 2.1 A/AA found zero violations in either language after the reload completed. Automated scanning does not detect the focus-loss issue. An earlier intermediate-state axe scan reported a scrollable-region warning while controls were disabled; this transient result was not reproduced in the completed state.
- The probe programmatically focuses the action before Enter; it does not establish a complete Tab sequence or screen-reader behavior. It does not cover the cap preview or test user-directed focus changes during loading.

## Focus-corrected candidate

Manifest SHA-256: `6f2a2434683c29197d37a6e75a076734cafe72743c82ef446e4c40de3af2e907`. Initial and edited-revision Enter activation restored focus to the enabled fit-selection button in both languages; the completed-state axe scans found no WCAG 2 A/AA or 2.1 A/AA violations.

The unregistered `ifc-selected-body-keyboard-focus-browser.test.ts` passed both language/edition cases (2 tests, 12 assertions). It holds an actual selected-source worker result, moves focus to an enabled test sentinel, asserts that focus before release, and verifies that completion preserves it. A prior probe using wireframe was inconclusive because that control can be disabled during loading.
