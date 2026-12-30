# Receipt-pinned Find and Go-to journey

`find-goto-journey.ts` is an additive standalone browser journey against the current XLSX editor tool engagements. It uses `tool.findCells` and `tool.goToCell`, the `xlsx-find/{window}/{sheetId}` and `xlsx-go-to/{window}/{sheetId}` input IDs, and real table cell `aria-selected`/visibility rather than the older name-box or formula-bar selectors. The fixture tests a plain text match, a formula's cached string match, and a Go-to target at `Z240` that must initially be offscreen and then become visible and selected. The EN/DE placeholders are checked against the live engagement labels.

The two Escape steps cancel **unsubmitted drafts** and assert that the current selection does not change; the Go-to case additionally checks that Escape does not reveal the destination. The current engagement in `✏️editor/🔎️find/view.rs` has `on_abort: None`, so this test does not claim that Escape cancels a search already running. A separate cancellable-job UI/contract is needed to test an in-flight cancellation. Find checks the authored cached result, not formula source text or recalculation.

List the five steps without starting a browser:

```sh
node --experimental-strip-types "$T/find-goto-journey.ts" --list
```

Run only after serving the exact candidate site and obtaining the SHA-256 of its `.semio-site.json`:

```sh
repo tools exec --light bun -- "$T/find-goto-journey.ts" en de --url=http://127.0.0.1:6290/ --receipt-sha256="$RECEIPT_SHA256"
```

The receipt is mandatory and checked before any browser session and again after each locale; verdicts and failure screenshots are written under `🗑️generated/find-goto-journey`. The generated workbook is Transitional; the default editor is Transitional and `XLSX_DIALECT=base` selects the wildcard Base editor. Strict is refused until a Strict fixture exists. The broad future specification in `xlsx-user-journeys.ts` is unchanged.

Cheap verification in this pass: `node --check` accepted the journey; `find-goto-journey-check.mjs` validated the neutral fixture against `find-goto-journey.schema.json`, verified six discoverable steps, rejected an unpinned invocation and checked for obsolete selectors. `find-goto-fixture.ts` wrote the exact workbook through the existing journey workbook builder, and `find-goto-fixture-oracle.py` independently reloaded it with openpyxl in formula and data-only modes, confirming the text, authored formula, cached result and distant destination. **No browser journey was run**, no served candidate or receipt was supplied, and these checks do not prove current mounted selection, reveal or cancellation behavior.
