# Layout canvas action ownership

The retained command work and synchronous editor dispatch now check the addressed mounted Blueprint instance before processing canvas pointer, drag or drop actions. An incoming surface label does not determine the action owner. Preview remains eligible for its own camera and page operations, and application commands still act on the shared document. A shape drop uses the same visible-page fallback as Add Frame, including when a previously selected page was removed.

The registered regression sends the same Blueprint-labelled drop through Preview and Blueprint. Its neutral fixture expects no mutation from Preview and one new frame from Blueprint. Scoped diff and pinned Rust syntax checks passed for the implementation and regression. The native run and a browser publication including these changes remain pending. The separately running browser build predates them.
