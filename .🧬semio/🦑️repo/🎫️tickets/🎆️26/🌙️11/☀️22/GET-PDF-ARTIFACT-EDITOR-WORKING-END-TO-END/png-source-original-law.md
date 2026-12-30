# Staged original-source PNG handoff law

`png-source-law/Cargo.toml` is a ticket-local isolated test crate referencing the real framework path packages for job, value, pixels and base64. Its `law.rs` includes the live renderer `📨️raster-data.rs` as a module, rather than copying or mocking it. The only local definitions are the renderer source module's enum and 2 MiB policy constant. The test uses `OriginalJobFixtureCaller` from the framework job testkit, enables its real per-turn heap receipt audit, and runs each cursor or PNG admission operation through `StepContext::with_original_source_effect` using the current Source grant. It posts the actual returned `RetainedCloneProgress` and performed work, and uses `close_original_effect_step` under the same caller's retirement turn for physical close.

The staged laws exercise an independently Sharp-encoded Adam7 PNG. They construct and fund a cursor, exercise one-short copy and capacity demands and retry, verify that the resulting paged source equals the original image bytes, deny the PNG paged-admission copy by one byte, then transfer the original pages to `PngDecodeJob::admit_paged` and verify their first backing address remains unchanged. Additional paths stage cancellation while the cursor is incomplete, cancellation after PNG source admission with no raster result, and a mismatched GIF/PNG URI prefix refusal followed by real retirement. Both cancelled paths use the real caller's cancellation token. These are staged expectations, not observed test results. The source URI is a stable local fixture string rather than the PDF `PageDraft` Arc; this law is not a PDF host or completed PNG pixel test.

First regenerate the independently encoded fixture, without requesting a heavy grant:

```text
repo tools exec --light node -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/png-decode-adam7-fixture.cjs
```

The repo `test-file --dry-run` selects the original ticket manifest, but that manifest would put the generated lockfile outside `🗑️generated`. Prepare a rebased generated workspace before the later run:

```text
repo tools exec --light node -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/png-source-law-prepare.cjs
```

The later repo-managed test command against that generated manifest is:

```text
repo cargo --store=shared --configuration=prototype -- test --manifest-path .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/🗑️generated/png-source-law/Cargo.toml -p ticket-png-source-law --lib
```

The original `repo test-file` dry run reports an 8,100-second test budget; use the generated-manifest command above to keep its lockfile in the generated folder. No Cargo compilation, test, capacity request or queued task was launched while Rel46 was active. The staged crate has not been linked or typechecked, so its API compatibility and all behavioral assertions remain unverified. Pinned nightly `rustc --edition=2021 -Zunpretty=ast-tree` parsed the law with stdout suppressed after the final change. This is syntax-only, not expansion, linkage or typechecking; the pinned toolchain has no installed `rustfmt` and no tool installation was attempted. The metadata dry run establishes runner selection only, not dependency resolution.

The named framework paths exist and there is no identified missing dependency yet; the private renderer source is included in this temporary crate as its own module, not imported as a public renderer API. Any actual dependency or version issue must be determined by the later repo-managed compilation. The fixture still needs deeper authenticated checks for paid source owner identity beyond pointer/length, all cancellation phases, malformed base64, PNG completion and independent decoded pixels, and the PDF actor's production Source/retirement topology.

The original and generated manifests each declare a separate `[workspace]`; all rebased dependency paths and the source path exist. The generated workspace makes the expected Cargo.lock location `🗑️generated/png-source-law/Cargo.lock`, which does not yet exist; no Cargo resolution was run to observe it. The repo Cargo wrapper explicitly uses its shared target/store and toolchain/registry caches, so compiler caches are repository-managed machine state rather than ticket-local. The repository source files are read through relative path dependencies; no Git mutation or build has occurred.
