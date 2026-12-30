# Public page organization smoke draft

`sweep-page-organization-draft.ts` is a ticket-only optional English/German browser journey. It opens four marked, differently sized pages; extracts the first page with the public inspector; navigates to page 2 and clicks the public Move page earlier control; Saves and verifies order B,A,C,D; navigates to page 3 and clicks Remove page; Saves and verifies B,A,D. It then reloads the locally persisted document and Saves again, and separately opens the previously saved PDF and Saves again; both outputs must still be B,A,D. Each phase has a bounded timeout/error and the context closes even on failure.

`page-organization-neutral.py` generates the portable input and checks every page's exact unique marker and media-box dimensions independently with MuPDF and pypdf, including extracted A, moved and removed states. It rejects missing/extra pages, wrong order, duplicated/missing marker and wrong page dimensions. `page-organization-neutral-test.py` passed all four positive cases and wrong-order/wrong-count cases generated independently with MuPDF. The browser draft passed Bun syntax validation. No real UI run or browser evidence is claimed.

The controls are anchored in the editable inspector: `🖼️page/🪟️windows/🦀️.rs:439-456` supplies localized insert, earlier/later and remove controls with page-dependent visibility; `🖼️page/🔎️inspector/🦀️.rs:311-314` supplies extraction; `🖼️page/🧭️view-controls/🦀️.rs:225-229` supplies previous/next and localized page counter. The draft uses `uiControl`, `reveal`, `session`, `runSteps`, `reload` and the real download/Save helpers. It reports the exact missing action key or malformed counter rather than silently switching to an internal command. The source defines both locales; whether their actual rendered controls and navigation remain simultaneously reachable is not established without a browser.

The inspector also has an Insert page after action, but the optional draft does not claim insertion coverage. The separately available `pdf-pane-journey.ts` ops flow includes an insertion check but is not part of this draft. No watcher, static acceptance plan or product source was changed.

After an independently sealed site is locally served and capacity permits, the optional standalone invocation from the repository root is:

`PDF_PANE_URL=http://127.0.0.1:<port>/ PDF_JOURNEY_OUT=page-organization-draft repo tools exec --light bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/sweep-page-organization-draft.ts' en de`

Use a fresh output directory and record the site seal separately. This draft does not verify the seal.
