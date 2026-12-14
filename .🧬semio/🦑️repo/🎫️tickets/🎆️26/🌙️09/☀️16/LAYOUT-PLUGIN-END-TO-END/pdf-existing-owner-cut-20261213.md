# Existing PDF ownership cut

No live source change was made. Layout I/O can plausibly stop depending directly on the full PDF artifact facade using two existing production component packages. This proposal is based on current source exports, not a compiled change.

`semio-s-artifact-stdio-pdf-schema-4` exposes `standards::v1_7::subsets::base::io::{import, export, foreign_artifacts}` and `schema::snapshot`. Its import is the same `semio-s-artifact-stdio-pdf-mut-family-11` import reexported by the facade. Its export is the module reexported by the facade. Its foreign-artifact module comes from `semio-s-artifact-stdio-pdf-inferences`; its snapshot comes from `semio-s-artifact-stdio-pdf-snapshot-2`, the same snapshot package reexported by the facade.

`semio-s-artifact-stdio-pdf-fonts` is the facade's exact font package. It also exposes `base::io::text_string` from the shared model package and reexports the same snapshot and foreign-artifact owners, preserving the identities needed by `FontCodec` and resource handling. There is no need to introduce an adapter or copy a PDF helper.

For `🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📦️packages/🦀️rust/Cargo.toml` under the Layout artifact, replace the `semio-s-artifact-stdio-pdf` dependency with these paths:

```toml
semio-s-artifact-stdio-pdf-schema-4 = { path = "../../../../../../../../../../🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/📦️packages/🦀️rust" }
semio-s-artifact-stdio-pdf-fonts = { path = "../../../../../../../../../../🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🔨️modules/🔤️fonts/📦️packages/🦀️rust" }
```

In `🚪️io/🔀️interchange/📕️pdf/🦀️.rs`, source the existing `io` and snapshot imports from schema-4, including the nested `PdfImage` and `PdfTextArrayItem` references; source `FontCodec` and `io::text_string` from pdf-fonts. In `📕️pdf/🏷️text/🦀️.rs`, use schema-4 for `PdfDictEntry`. In `📕️pdf/🏷️text/🧪️tests/🦀️.rs`, source the text-string fixture decoder from pdf-fonts. In `🔀️interchange/🧪️tests/🦀️.rs`, replace all three direct PDF facade imports with schema-4. The independent PDF test oracle remains unchanged. Search all `🚪️io` Rust files for the former crate path after the edit.

Read-only production-dependency traversal of the PDF-owned manifests reached 70 packages from schema-4 and 28 from fonts, with no full PDF facade, Layout dependency, or missing PDF package. This scan does not prove non-PDF transitive edges. The currently resolved Layout I/O → PDF facade → schema-4/fonts graph offers the stronger existing-graph cycle argument for the same feature and target configuration; a Cargo check remains the final proof. Do not infer measured memory improvement from the earlier invalid directory-wide prediction.

When the shared compile lane is available, run the focused Layout I/O tests through the managed Cargo ingress. Include `pdf_page_text_matches_the_independent_pdf_reader`, `pdf_paint_transform_and_alpha_images_match_the_independent_reader`, `non_ascii_pdf_text_keeps_utf8_native_style_ranges_through_idml`, the marked-text fixture, and `pdf_paths_keep_separate_unpublished_page_sources_without_placeholder_references`. Then run the existing scoped editor check and inspect the resolved graph and actual compiler telemetry. None was run for this proposed patch.

After the Native 0022 source cut was sealed, the described five-file Layout I/O change was applied. Managed light Python `tomllib` run `20261213T115511011Z-47052-1pp5w5` parsed the manifest, resolved both new package paths and verified their declared package names, and found no old direct facade path among 52 Layout I/O Rust files. This is a dependency and source check, not a Rust typecheck or functional test; those remain pending the shared compiler lane.
