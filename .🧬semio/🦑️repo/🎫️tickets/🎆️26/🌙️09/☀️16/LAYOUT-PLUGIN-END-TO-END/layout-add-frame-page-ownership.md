# Layout Add Frame page and identity

Add Frame is an application command that writes shared document history. Without an explicit page it formerly targeted the document's first page even when invoked from another page. It now resolves the current Page option from the invoking Blueprint or Preview and uses the same page fallback as canvas rendering. An explicit valid page overrides the window option. An empty field uses the window option and an unknown explicit page produces no mutation. The command does not change either window's settings.

Frame identity formerly came from the number of frames on the target page. Retaining a higher-numbered frame after a deletion could cause a duplicate-ID refusal on the next Add Frame. The command now uses the framework entity identity derived from the exact admitted operation, so authoring the same frame slot on different pages or at different times does not reuse an ID. The placement index still comes from the current target page. The frame-patch test now follows the returned document identity.

A neutral fixture covers Preview on Page 2, Page 1 override, an empty argument, and an unknown explicit page. It also contains three independently reproduced SHA-256 identity values. The native registered test exercises the actual command but is pending. The active browser build uses a sealed cut from before this change. A scoped whitespace check passed and pinned Rust parsing is queued.

## Add Page and page-drop identity

Add Page had the same count-derived collision. Its new shared page identity comes from the admitted authoring operation. The app takes the page to focus from the emitted Create Page mutation, so the invoking window selects the committed page and the other window keeps its own setting. This also covers a page created through Canvas Drop and prevents a dropped request with no Create Page mutation from selecting an invented page. Page creation reuses the visible-page fallback when copying dimensions and template attributes.

The registered regression changes Preview's template width, creates a page from Preview, and adds frames from both windows to demonstrate their distinct page targets. It then deletes a non-final page and creates another with a new identity. Its fixture and source are ready. A scoped diff check and the pinned Rust syntax parse passed for the implementation and the initial regression. The native test and a browser publication including these fixes are still pending.
