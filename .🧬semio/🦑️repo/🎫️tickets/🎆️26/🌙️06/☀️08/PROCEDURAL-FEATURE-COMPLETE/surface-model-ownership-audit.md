# Surface paint model ownership

The paint model declared held previews, resend and compaction at model-owned paths that were absent. Their implementations remained under gesture while gesture already imported the model modules. Moved all three implementations, the nested patch, and compaction’s existing test into the model. Exposed the previously crate-private items to their consuming paint crate; patch gradient sampling now resolves to the model’s gradient function and resend imports the stroke cap from the pixel-keys owner.

Before the change, repo limits reported three missing module paths on the model source. Afterward the same check reported nothing near or over limits. The existing model compaction test was requested via repo test-rust semio_framework_surface_paint_model::compaction::tests::a_simplified_path_stays_within_a_quarter_pixel_of_the_drawn_one; the repository Cargo ingress started dependency provisioning and completion is pending. The paint crate’s existing held-preview unit tests exercise the cross-crate reexports. Native compilation remains to be verified.

The repository ingress finished provisioning the framework’s 730 locked crates. The test compilation is waiting for machine capacity. A source-level review found no old gesture-path references in Surface Rust sources; all former crate-visible declarations used by the paint consumer now cross the crate boundary, while internal bookkeeping remains private.

The targeted Surface model compaction test was cancelled on coordinator instruction after about 2,849 seconds waiting for its initial memory grant. Cargo compilation never started; no test verdict was produced. Its locked registry provisioning was retained.
