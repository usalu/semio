# Short stage and patch-overlay boundaries

Read-only inspection of repo's stage code and CLI help; no stage, overlay, lock resolution, promotion or build was created.

The normal repo land checkout implementation writes a staged source to <stage>/tree/<repository-relative-path> and its base image to <stage>/base/<sha>. The stage lock implementation first calls landChangesetV1 on that normal stage directory, then invokes withStageOverlayV1; after resolving every affected lock in the overlay, it calls landCheckoutV1 and writes each changed lock back to <stage>/tree/<repository-relative-lock-path>. The overlay is not the stage. Its own path comes from checkoutShortParentV1 and a compact lane/hash name (normally ~/.l/<4 hex>/st-... on the checkout device, and a declared 64-character maximum for the overlay root). An illustrative short overlay plus the PDF view manifest is 170 UTF-16 code units / 226 UTF-8 bytes. The overlay root itself is not a supported replacement for the required stage directory or the staged lock outputs.

Even an illustrative minimal ticket-local <ticket>/s/tree/<PDF-view-Cargo.toml> is 245 Unicode scalar values, 261 UTF-16 units and 339 UTF-8 bytes. The user asks for 256-character cross-platform paths. The actual stage-run code resolves the supplied stage directory with realpathSync; a short symlink to the ticket would not shorten its canonical stage directory. A short physical stage outside the ticket would not meet the instruction that temporary files belong inside the ticket. No compliant topology for this normal stage has been found, and none was created.

There is a separate patch-stage.json route: stage cargo detects it and uses withPatchOverlayV1 to materialize a short, managed, throwaway overlay from validated patch bytes. Its patch reader accepts only existing regular, non-symlink source files below ✏️s/, requires diff --git headers and matching pre/post hashes, and cannot represent a new manifest or a framework source change. It is not the input route used by stage lock: stage lock calls landChangesetV1 before its normal overlay, does not call withPatchOverlayV1, and writes resolved locks under the normal stage tree. Stage cargo's patch overlay is removed afterwards, so it is not a supported way to save the complete affected lock closure as a reviewable stage. The existing pdf-full-casefold-stage.patch also lacks that patch-stage descriptor and contains framework and new-file sections. No stage-cargo or patch test was run.

Relevant source locations, relative to 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land:

- 🟦️.ts: landCheckoutV1 and landChangesetV1 (normal stage tree).
- 🎭️stage-run/🟦️.ts: stageOverlayPathV1, withStageOverlayV1 and withPatchOverlayV1 (short execution overlay and canonical stage directory).
- 🎭️stage-run/🔒️lock/🟦️.ts:60–94 (normal changeset, lock overlay and staged lock write).
- 🎭️stage-run/🦀️cargo/🟦️.ts:148–159 (patch selection for stage cargo).
- 🎭️stage-run/🩹️patch/🟦️.ts:26–41 (existing ✏️s/ sources and patch validation).
- 🏠️overlay-base/🟦️.ts (short managed overlay parent).

A clean tool-owned improvement would extend the supported stage/lock protocol to accept a bounded patch changeset including framework and new files, resolve it in the short managed overlay, and return a reviewable changeset/lock representation that does not materialize long nested source paths inside the ticket. That is a tooling change requiring its own authorization, schema and tests; it is not a currently supported command. Another compliant topology may exist outside the inspected code, but none has been verified. Do not silently use a stage outside the ticket or create over-limit paths.
