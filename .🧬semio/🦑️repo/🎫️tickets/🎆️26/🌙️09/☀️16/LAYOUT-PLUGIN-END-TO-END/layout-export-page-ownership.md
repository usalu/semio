# Layout export page ownership

PNG, SVG and STEP now use the visible page of the originating Blueprint or Preview window when no page is supplied. If a shared edit deletes the configured page, the export uses the first remaining page, matching the canvas. Explicit page arguments still reach export validation. Untargeted PDF, IDML and Package downloads continue to use document scope.

The retained command resolves at most one page per funded, cancellable turn before copying download metadata. The scan compares against a bounded page identity and skips the scan for a document that exceeds the existing export page limit. Resolved metadata borrows the exact input snapshot's page identity.

Ten neutral fixture cases cover a valid window page, a deleted page, explicit overrides and invalid explicit values, document-wide formats, an untargeted window and an empty document. A SQLite oracle reproduced the target and turn count for all ten. The pinned Rust 2021 parser passed both touched sources and the scoped whitespace check passed. The native regression and a browser publication including this change remain pending.
