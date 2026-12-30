# Thumbnail selection action ownership

The bug remains unfixed in production. Thumbnail render selects current object-domain paper IDs, then serializes every selected page as one UiText at 🖼️page/🔭️view/🖼️thumbnails/🦀️.rs:157–159,207–219. Once that text exceeds the 512-byte limit, section construction fails.

The neutral fixture thumbnail-selection-cases.json and JSON schema were validated with AJV; thumbnail-selection-oracle.cjs used SQLite independently to sort and filter selected page indices. The 155-, 156- and 10,000-sparse-page cases measured 511, 515 and 58,765 bytes respectively. Its bounded marker is a protocol illustration, not implemented product behavior and not evidence that edits or extraction work.

A correct shared solution needs two distinct execution routes:
- edit-pages currently decodes an action into PdfPageEdit payload, then navigation_edit parses text and calls batch_pages (🖼️page/🎬️actions/🦀️.rs:120; 🧭️navigation/🦀️.rs:217–227). Select the actual action instance’s object domain, capture a typed page-index source, and pass that source directly to the mutation owner; preserve the ordinary manual text command separately.
- extract-pages is intercepted by PageAuthoringWork, not just emit_page_edit. Its ArtifactCommandInputs includes the current owned interaction; Job::Extract currently stores string groups and ExtractJob::new parses them (🖼️page/✍️authoring/🦀️.rs:1549–1566,1793–1849,1857–1866; 🔌️plugin/🧵️retained-command/🔖️checkpoint-and-work-contract/🦀️.rs:94–105). It needs a retained typed selection source built in bounded paid turns, cancellation, source revision/instance custody, and safe retirement; an unbounded Vec or string gathered in one callback would not meet the intended contract.

The strip and interaction must use the same mounted instance, including prototype and kit. Capture selection at the correct operation boundary so later selection changes cannot change in-flight work. Check empty, stale and mixed non-page objects, no partial action, duplicate/dedup/order, selection of all pages, extract output, undo and cancellation. Existing text-entry actions must keep their current semantics. The full fix also requires a safe bounded title rather than displaying all selected numbers.

No production edits or heavy checks were performed. The two retained execution owners and paid ownership have not been implemented or compiler-validated.

The retained command job owns an Arc<InteractionState> for the admitted operation and retires it as a paid lease (🧵️retained-command-job/🦀️.rs:16,95,191,295). Therefore per-turn input.interaction reads a stable admitted source for that operation, not a later mutable live selection. That does not by itself provide a paid growable output collection or validate that the correct mounted instance supplied the admitted interaction.
