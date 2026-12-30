# Fresh history Pages release gate — December 28

The desktop offline document-library exercise now invokes the registered documents.fresh-history command using its English or German label. It verifies the active copy has the localized fresh-history name and a new persistent identity, while the named source remains at its original identity. It reopens the curated panel and checks its nonzero source quantity is preserved. The switch is awaited using the browser document last-active key before reopening the library.

Both desktop locale results must explicitly report freshHistoryVerified for staging. The language-neutral Pages gate fixture supplies a positive result and missing-field cases; the staging test checks omission in either locale and the existing valid staging path. Before the gate implementation this test failed with a missing expected rejection; afterward the stage test passed. The smoke script passes Node syntax validation.

No Chromium or native compiler was started: the retained package predates the required shell fix and cannot validate this browser path. The full bilingual offline smoke, including its UI selectors and curated quantity, remains to be verified against a newly prepared release.
