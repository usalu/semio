# DIN 16798 actor source capsule

The actor has a closed text-draft source selector. A retained original picker must name the reserved `semio:original-text-draft` action and use target layout `[DRFTSRC1, publication revision, four little-endian words of the SHA-256 digest of the canonical UTF-8 destination path, 0, 0]`. The actor validates that shape before admission and projects the selector only after the same typed intent is adopted against the live loan. Other actions project no selector, regardless of their opaque placement words. The existing paid public capsule budget is retained and accounts the projected selector. This primitive does not itself establish that an arbitrary issuing app chose a valid path or mapped publication revision to canonical base revision; the dedicated producer must prove both.

The host recognizes only the exact selector schema. Until an authoritative pending draft is registered and matched, the real document-load effect sends cancellation on the actor exchange and throws `original-media.draft-unavailable`; it never opens a file or reports completion for this mode. File selection remains the no-selector mode. No producer, browser draft capture, source-owner match, parser or mutation is connected yet.

Managed Bun run 20261212T214950654Z-34501-q34drd passed eight neutral host-selector rows, foreign instance rejection, actor-loan cancellation and surfaced cancellation failure. The preserved runner is din16798-source-selector-check.ts. Rustfmt parsed the actor files in 20261212T214853580Z-57783-4ligc8 and the final capsule plus native test in 20261212T214928413Z-3886-b2vj6k. Neither native compile/test nor full browser effect has run. The existing test-file route is blocked by the unrelated CAD package resolution described in the companion report.

When capacity opens, the focused actor test is:

`repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --offline --locked --manifest-path '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/📦️packages/🦀️rust/Cargo.toml' --lib original_media::raw_picker_pack::text_source_selector_tests::actor_text_selector_matches_neutral_law -- --exact`

The exact test must report one passing test. Before replacing refusal, implement authenticated action issuance and captured owner correlation including operation/generation, instance/document, canonical revision, UI revision, scope and exact destination digest; test superseded pending owner and cancellation at both sides.
