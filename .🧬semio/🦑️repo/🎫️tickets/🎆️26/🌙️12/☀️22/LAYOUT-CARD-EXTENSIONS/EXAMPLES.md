# Lane `examples` (closed out, nothing compiled or verified)

## Done (in the tree)
- `🖼️assets/🔗️linked-asset/🗣️.dsl.semio`: the four `content="{}"` cards now have real content.
- New, never run: `📚️examples/🧪️tests/🦀️.rs` (round trip, validate, preflight; linked-asset only), its mount in `📚️examples/🦀️.rs`, dev-deps `editor-panels` and `serde_json`, `documents` rows in the cases JSON, one added case in `🟦️.test.ts`.

## Open
- brochure, poster, performance are NOT listed. Uncanonical inputs: `T/examples-unfinished/{brochure,poster,performance}.dsl` (generator counts: 6 pages / 41 frames, 1 / 14, 20 / 200; PNG, SVG and OBJ assets made here, embedded).
- Never parsed, validated or preflighted. `examples verify layout` passed before these changes only.
- To finish each: copy to `A/🖼️assets/<📖️brochure|🪧️poster|🏋️performance>/🗣️.dsl.semio`, add the leaf `📚️examples/<same>/{🦀️.rs,🟦️.ts}` (as `🔗️linked-asset`), mount it, list it in `📚️examples/🛂️manifest.json`, `LayoutPlayApp::examples()`, the cases JSON and the TS id list, and add it to `source()` in the Rust test.
- Both TS and Rust tests still need a first run. `allowedWarnings` `image-low-resolution` for linked-asset is an assumption.
- Languages: `ExampleSource` holds one document, so only labels are localized; the drafts are bilingual EN/DE in content.

## Canonicalise
No command exists. Add temporarily to `📚️examples/🧪️tests/🦀️.rs`, run, remove:

```rust
#[test]
fn zz_temporary_canonicalize() {
    for id in ["linked-asset", "brochure", "poster", "performance"] {
        let document = parse_dsl(&source(id)).unwrap();
        std::fs::write(format!("<scratch>/{id}.out"), print_dsl(&document)).unwrap();
    }
}
```

`repo --language=en cargo --store=shared --configuration=prototype -- test --manifest-path '<L>/Cargo.toml' -p semio-s-artifact-layout-layout-examples -- zz_temporary`

Copy each `.out` over its asset. The one attempt waited over 10 minutes for a cargo lane (blocker g1-m17-348) and was cancelled.
