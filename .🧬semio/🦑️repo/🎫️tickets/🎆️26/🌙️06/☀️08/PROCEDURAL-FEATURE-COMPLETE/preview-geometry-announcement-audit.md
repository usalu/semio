# Standalone preview geometry feedback

Source-level reproduction: focus the 2D Width range and change its value with an arrow key. The native range exposes its changed numeric value, but the resulting rectangle description is updated only inside the non-focusable SVG image’s <desc>, referenced by aria-describedby. Focus stays on the range and the description is not an aria-live/status region, so no automatic geometry-result announcement is requested; a screen-reader user must navigate back to the image to discover the resulting width and height. This is a DOM/ARIA contract observation, not a claim that a particular screen reader was exercised. The same applies to 3D profile/column descriptions.

The neutral preview-description fixture and site.test.tsx:102–108 verify the image’s accessible description changes after a synthetic range change; they do not check a live result announcement. Scoped proposal: keep the current image description and add a separate visually hidden, polite atomic status per preview that receives the localized evaluated geometry description after a real value change, with deduplication/debouncing suitable for rapid range motion and no cross-card announcements. Test the neutral 2D/3D fixture against actual focus, independently scoped status text, value change and no announcement for a no-op; verify real assistive technology behavior separately before claiming it. Preserve native range accessibility and existing image description. No source was changed and no browser or build was run.

Source receipts 20261228T112932336Z-26513-dxj857 and 20261228T112939576Z-31009-qucva9.

## Implemented

Each preview now retains one initially empty polite atomic status and updates it with its localized geometry description when a geometry slider changes. The SVG description remains intact and focus remains on the slider. Repeating a value or moving the 3D camera produces no status DOM mutation; a geometry reset returns the description to the default. Existing download status selection was narrowed to its original non-atomic owner. The neutral preview-description fixture carries the initial status expectation.

The full React Testing Library/jsdom site suite first showed two expected missing-status failures (20261228T113118997Z-86681-vj19xi) and then passed 39/39 including the no-op and camera mutation checks (20261228T113157681Z-8116-hm5vhx). This verifies DOM semantics only; no assistive technology or browser was run, and the installed preview is not updated by this source change.
