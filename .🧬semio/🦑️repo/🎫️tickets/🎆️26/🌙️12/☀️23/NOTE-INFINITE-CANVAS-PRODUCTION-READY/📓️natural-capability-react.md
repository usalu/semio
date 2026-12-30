# React natural-file capability

The React shell now reads paired `pagedMaximumBytes` text defaults, rejects missing, mismatched, noncanonical, overflow and over-limit values, and permits positive values only for binary files. The natural-file extension permits compound dotted suffixes. The paged route derives its bound from this declared capability and sends only the existing four declaration fields. A zero value disables paging. The picker delegates to the existing longest-suffix resolver, and save naming retains matching compound extensions.

The shared capability corpus is checked with AJV and used by React tests. The focused browser exchange suite passed 27 tests and 5309 assertions, including Note threshold routing, four-field wire and case-insensitive compound suffix precedence. A direct Bun invocation of the separate Vitest shared-replacement suite could not run because Bun lacks `vi.hoisted`; it was not treated as a successful test. No native build ran.

## Transfer regressions and portable names

The installed Vitest runner was invoked through `SEMIO_LANGUAGE=en repo tools exec --light node -- node_modules/vitest/vitest.mjs run --config <ticket>/natural-transfer-vitest.config.mjs`, one worker. After updating stale paired metadata fixtures and the two edited-save cases to supply the fresh readback required by the existing retry contract, eight files and 182 tests passed (run `20261227T002809386Z-20640-iuiq7o`). jsdom printed its unsupported navigation warning. The focused Bun exchange run passed 27 tests and 5321 assertions (run `20261227T001922060Z-97057-ju3r2v`).

Toolbar Save retains ordinary spelling and compound suffix case, while repairing Windows device names and unsafe or oversized stems using the Note export limits and character policy. The fixture includes reserved mixed-case and superscript devices, compound suffixes and a long multibyte name. Python 3.14 `ntpath.isreserved` independently accepted all 18 expected names and their UTF-8 length (run `20261227T002809381Z-20641-wflokx`).

The React Note entry currently supplies `S_FORMAT_CATALOG_V1` unchanged. Its producer imports generated `stdio-format-claims.json`, which has no Note rows. The Note artifact codec knowledge fact is not consumed by that React port, so initial `.note.json` picker resolution still needs a catalog producer and owner mapping.

## Mounted Note catalog

The picker now augments its supplied catalog from the actual loaded `s.note.note@1/*#editor` only when its paired natural declaration is exactly the Note JSON codec. The suffix-only claim resolves to `s.note.note@1/*`; no MIME claim is added, so generic `.json` stays with the original catalog. Existing claims are retained and a foreign `.note.json` suffix becomes an ambiguity rather than being replaced. The language-neutral fixture covers mounted and unmounted Note, generic JSON, and a foreign conflict; AJV validates it. The one-worker installed Vitest run passed eight files and 183 tests (`20261227T003114376Z-26092-qaqoyq`), with the usual jsdom navigation warning.

## Domain-neutral mounted catalog

The Note-specific augmentation above has been replaced by a domain-neutral composer. It parses the actual loaded editor surface id using `parseSurfaceAppId`, obtains the natural codec from its paired validated declaration, and derives the owner coordinate from that id. It adds suffix-only claims, retains existing catalog MIME claims, merges a same-kind suffix only for the same owner, leaves foreign or unowned same-kind claims intact, and keeps distinct-kind suffix collisions ambiguous. Conflicting mounted owners of one kind are not adopted. The AJV-validated fixture now includes Note, a different compound editor, existing generic JSON including MIME-only resolution, an unmounted editor and a foreign collision.

The one-worker installed Vitest suite passed eight files and 183 tests (`20261227T003502527Z-30388-5uy791`); the additional MIME-only case then passed the focused test (`20261227T003533499Z-31061-fvlagk`). The usual jsdom navigation warning appeared in the broader run.
