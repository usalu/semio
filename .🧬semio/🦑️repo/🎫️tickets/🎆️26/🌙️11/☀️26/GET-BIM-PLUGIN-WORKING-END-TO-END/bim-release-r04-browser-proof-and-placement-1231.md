# BIM release revision r04 browser proof and placement

## Browser acceptance

The smoke and speed harnesses used opposing assumptions about window IDs. The smoke required instance-addressed IDs, while the speed probe required direct IDs. They now use the same [exact window selector](site/window-surface.mjs) for both forms. The serialized speed probe receives the same selector and readiness function as its Playwright driver. Browser startup also reports a confirmed BIM actor trap directly.

A canvas element and a published mesh record are insufficient evidence of an actual drawing. The World smoke and Viewer role round-trip now require a positive draw receipt for the active scene revision, together with the expected authored mesh. The witness understands inline indices, packed indices and content-addressed mesh records. It verifies the recorded draw belongs to the scene and rejects stale revisions, empty buffers and invalid receipts.

The [loopback Chromium diagnostic](bim-pages-draw-receipt.ts) exercised the actual installed Editor with its unchanged release descriptor. Run `20261231T190452008Z-45165-r4wvvp` exposed the obsolete inline-index assumption. Corrected run `20261231T190554610Z-59840-f0bjhi` passed: direct World address, scene and draw revision 1, 72 vertices, four published content-addressed mesh records and a draw from the expected scene. This is Editor evidence for the installed baseline. The candidate's Viewer and full browser suite still need the rebuilt artifact.

Run `20261231T190729848Z-82122-bmvp3x` passed 58 tests and 318 assertions across browser surface and draw evidence, the speed probe and proof, suite closure, resource routing and component cancellation. The current reviewed browser closure contains 89 files with identity `42f2da50c11c39e5d942881a5f493bb88b8264a3a1fbdd8f8ded51d47c795061`. The candidate evidence pipeline captures and binds the exact closure it executes.

## Component placement and release

The [placement review](component-cancel-preview-review.md) fixes a stale ghost after pointer cancellation. Lost and Escape clear the last pointer as well as the hover, so a subsequent rotation or typed option cannot regenerate a ghost at the cancelled position. Fresh pointer movement resumes normal preview. The [shared worktree review](bim-component-cancel-shared-review.json) records the equivalent applied change and rig regression. The event model failed on the frozen preimage and passed with the correction. Rust compilation and the added native gesture test remain pending.

The 96-row review `🗑️generated/bim-release-review-r04.json` has SHA-256 `6d890799082d45687ef51de087c55554158268ae5e75226fca6dff1d9f7fc4fc`. The exact ancestry check `20261231T190747514Z-86073-xk8vty` matched all 47 layered replacements, 14 frozen replacements and 35 additions. The append-once selection `ef2161dc67065993861640d75e0c2859e921cb89cd94d7cee62f45117b09fc7c` links to r03. Source assembly had not begun when the r03 continuation handed over the lease.

Run `20261231T190824604Z-94549-x2ivxn` confirmed the live native resolver `20261231T160934492Z-52946-eoa579`, native verifier `20261231T161052548Z-55134-vdpc9z` and revised release continuation `20261231T190810519Z-91441-izey34`. The native resolver remained at workspace lock 248 of 254, awaiting quick-mask Rust admission. A new source or packaged release receipt had not been generated. The local Pages descriptor remained `4064e1a5e144c07498fbaa7794eed5c209fbae519c459a2f0e556d3738a1d17a`.
