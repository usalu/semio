# Native 0023 Compile Watch

The held source cut bcee55e788b4 cleared the 1,037-unit component source admission, then prototype-00 exited 101. Its first diagnostic is E0432, unresolved semio_framework_io_base64 at Layout engine export/🎨️faithful-primitives/🦀️.rs:255, inside svg_webp_chunk_end. The live export crate manifest 📤️export/📦️packages/🦀️rust/Cargo.toml does not declare semio-framework-io-base64, although the module belongs to that crate. The source and manifest were only read. Diagnostic owner: .cache/b/r/m/components/runs/wHP49JU/l/cargo-prototype-00.log.

The native-build log also emitted nonterminal library memory advisories for layout-diff (1622 MB) and draw-member-decode (1558 MB) against a 1536 MB budget. Neither was reported as the compile failure.

## Manifest repair and remaining API mismatch

The full captured compiler log contains exactly E0432 for semio_framework_io_base64 and E0433 for semio_framework_intrinsic_size, both in the same live export module. Added only those two first-party path dependencies to its actual export crate Cargo.toml, as neither is declared in the workspace dependency tables. Node plus @iarna/toml checked both exact package names, normalized owner paths and package reexports. Base64 exposes the called public decode_standard_quad. The intrinsic-size module instead has private fn webp_dimensions(bytes: &[u8]), whereas the export source calls a public two-argument function with the complete decoded length. Thus adding the dependency alone does not compile the export route; replacing it with header-only raster_dimensions would not verify the declared extent. This further public/paid contract issue needs the intrinsic-size owner or another exact framing owner, and no such change was made. Identity check run 20261213T130248733Z-99561-8ia3kv. No Cargo build was started.

## Bounded WebP extent owner

Restored the called public intrinsic-size operation over the existing header parser, with exact RIFF length, first-chunk size and odd padding, VP8L version and dimensions overflow checks. The existing raster_dimensions route retains its original header-only parser. The existing neutral WebP prefix fixture now includes ten cases, including extra total, an even-sized chunk and missing odd padding; its existing Rust fixture exercises the public operation. The pre-existing Rust test was not run. Rust 2021 parser passed 20261213T130357060Z-237-qtpupj. Independent Sharp lossless encodes/metadata for 1×1, 3×2 and 9×5 and SQLite RIFF length/padding checks passed 20261213T130419162Z-463-0hsitq. Those checks do not execute the Rust operation. Next Rust target: semio-framework-intrinsic-size --lib webp_prefix_matches_neutral_vectors, followed by the Layout export crate check.

## Adjacent raster API audit

Read-only inspection of faithful-primitives and its live owners found no additional concrete signature or privacy mismatch. ImageDecodeInput fields and limits, job admission/progress, five demand methods, advance and take_result match the live common image decoder. The 2 MiB source, 4,194,304 pixel and 512 chunk limits fit its admitted ranges. The base64 quad index is an encoded-byte offset, as passed by the WebP route. The bounded intrinsic-size public call matches the newly restored function. These are source checks only; the managed wasm export compile is the authoritative pending test. No production changes were made for this audit.

## Actual focused wasm verification

Ran the managed `repo cargo --store=shared --configuration=prototype --parallelism=1 -- check --manifest-path <Layout workspace> -p semio-s-artifact-layout-layout-engine-export --target wasm32-wasip2 --lib`. Cargo checked the actual Layout I/O and export crates and finished the optimized dev profile in 5m32s, with terminal exit 0 at 13:11 UTC. Its full log is retained locally under the ticket’s generated output. This typechecks the compile repair; the Rust WebP fixture, built component and user journey are still separate verification. Native 0024 was started afterward.
