# Shared spatial preview rows

The spatial canvas marks borrow placement and playback rows from the decoded solver frame. The layout renderer, picking and pointer dispatch can use those rows without first allocating a second copy. Geometry before the first published preview still comes from the authored document. A live frame that differs from the best layout still omits the best layout's playback sequence.

The focused probe used the production frame selection and marks assignments. It first failed on pointer identity with the original copy. After the change, five language-agnostic cases agreed with independent SQLite frame and sequence selection, and the borrowed rows and sequence had the same addresses as their sources. The product test also checks the populated pallet preview. The stale waiting-page test now calls the current frame-extent API.

The Nest limits check reported zero over. Native typechecking and a fresh browser run remain pending. The renderer still decodes the published model and builds the geometry required for its visible frame.
