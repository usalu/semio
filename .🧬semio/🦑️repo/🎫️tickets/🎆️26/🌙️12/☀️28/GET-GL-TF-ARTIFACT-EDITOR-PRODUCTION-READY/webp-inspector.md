# Inspector WebP source preference

Scene material selection and the inspector now share one verified EXT_texture_webp-first selector. The new model API returns the selected image bytes directly, so inspector texture and unused-material slot previews do not decode the selected URI twice. If the scene-selected WebP is too large for the inspector thumbnail, the inspector deliberately attempts its core image; this is only an inspector display fallback and does not change scene selection. A wrong MIME, missing index or unreadable extension uses the scene core fallback.

The Node-generated neutral fixture covers extension-only, preferred, wrong-format, corrupt, missing and oversized alternatives, including no core fallback. Rust assertions target both localized inspector surfaces and scene selection. Node fixture generation and four Rust syntax parses passed; native compilation and test execution are pending. The existing MIME checker validates container signatures, not complete image bitstreams.

The seven fixture cases now use independently decoded PNG and WebP image bytes for the displayable inputs. Sharp confirmed actual image dimensions and format for both alternatives, refused the corrupt input, and reproduced the expected selected scene and inspector sources, including the oversized thumbnail cases. Rust execution is still pending.

The binding-order test now passes the typed image availability used by the updated material selector. Its earlier Boolean argument would prevent the native test target from compiling. The corrected test passed syntax and scoped whitespace checks.

## Read-only type preflight

The binding-order test retained a stale `&[true]` argument after `record` changed to `&[ImageAvailability]`; the parent corrected it to `ImageAvailability::Other`. All production `record` callers inspected now pass the enum slice. `ImageBytes` is public, its exposed `GltfViewBytes` is public, and its slice dereference supports the inspector thumbnail call; the returned lifetime follows the snapshot. The new cancellation override has the same `Result<(), Fault>` signature as the reactor trait and delegates to the component method. These are source-level checks, not a compilation or runtime test.
