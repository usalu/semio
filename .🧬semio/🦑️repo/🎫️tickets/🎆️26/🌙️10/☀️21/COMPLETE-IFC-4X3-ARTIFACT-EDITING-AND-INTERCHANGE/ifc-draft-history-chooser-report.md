# Draft history chooser candidate

The exact replacements in `ifc-draft-history-chooser-patches.json` target R106 frozen app and HTML. Each of the 16 replacement anchors occurs exactly once in its baseline. No live or frozen source was edited. Apply as a single staged batch alongside the history core and draft-store capture/encoding exports. The app expects `captureIfcDraft`, `ifcDraftStorageEncoding`, and the trailing encoding and progress parameters specified by the core owner.

The chooser freezes the selected document head independently of the selected revision, binds a fresh UUID to new opens, and publishes bindings with models. Explicit save appends against that head; a conflict leaves the model intact, while the separate-copy action uses a fresh UUID. Dialog labels and statuses are English and German; selection and pagination are bounded. Listing, reading, replay and saving use the existing cancellable operation path. Opening another model asks explicitly before replacing the current model.

The interaction schema and neutral cases precede the browser scenario. `ifc-draft-history-chooser-browser.test.ts` validates the cases with Ajv and tests the UI through Playwright against an isolated staged server supplied in `IFC_CHOOSER_URL`. It has not been run, and neither a full typecheck nor browser verification has been completed. In particular, broader cancellation, missing/corrupt data, both IFC replay paths, revision pagination and accessibility checks remain required before shipping. The host capacity gate refused a lightweight tool request, so no browser was launched. The 22-assertion history-core transaction test reported separately does not validate this UI.

Light verification passed in receipt `20261228T053657960Z-20011-l6g48s`: Ajv accepted the neutral cases, all 15 anchors were unique and Bun transpiled the patched app syntax. This is not a typecheck or UI execution.

Chooser hardening adds a nonblocking, focus-managed replacement confirmation, responsive dialog sizing, and previous-page cursor stacks. The browser test now covers the confirmation, cancellation focus and narrow viewport; it remains unrun.
