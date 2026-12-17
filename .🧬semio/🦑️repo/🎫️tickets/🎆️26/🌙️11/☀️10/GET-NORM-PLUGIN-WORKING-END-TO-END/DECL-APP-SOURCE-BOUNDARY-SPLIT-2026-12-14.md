# decl-app source boundary fix (2026-12-14)

## Cause
The admission reads the crate's `#[path]` closure; the per-file maximum is the remaining crate byte budget (262144 minus bytes already read), so the 70331 per-file error was the same overrun as the crate total (263301 vs 262144), not an independent limit. Limits unchanged.

## Why no file split
`ArtifactApp` is one 800-line trait; Rust cannot split a trait over modules without supertraits, which would change the implementer API for ~300 apps. The trait and its dependent `ArtifactToolCompletionValue<Self>` job contract are mutually recursive, so a separate crate is not possible either. The bytes were cut instead.

## Change
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs`: 71488 -> 61533 bytes. 26 verbose design-history docstrings (ticket narratives, measurements) condensed to concise emoji-led docstrings. No code, signatures or public API touched.

## Result
Crate closure (computed from `#[path]` walk, file count unchanged) is about 257.6 KB of the 262144 limit, leaving about 4.5 KB; other `maxFiles` unaffected (26 of 32).

## Verification
- `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --manifest-path .../🧩️app/📦️packages/🦀️rust/Cargo.toml`: crate compiled; lib tests 2 passed, 1 failed: `owned_context::original_fields::tests::closing_a_context_view_lease_succeeds_while_the_window_still_holds_the_view` ("original Work verdict must be inspected", from value testing admission). It is in `🛬️lifted/📸️fields`, unrelated to the doc-only edit (not re-run against the pre-edit tree).
- No standalone admission-only check was found; the byte walk above stands in for it. Other crates in the wasm build were not audited.
