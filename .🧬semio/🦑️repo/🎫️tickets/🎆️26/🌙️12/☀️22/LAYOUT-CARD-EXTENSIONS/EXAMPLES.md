# Lane `examples` (closed out, nothing compiled or verified)

## Done (in the tree)
- `🖼️assets/🔗️linked-asset/🗣️.dsl.semio`: the four `content="{}"` cards now have real content.
- New, never run: `📚️examples/🧪️tests/🦀️.rs` (round trip, validate, preflight; linked-asset only), its mount in `📚️examples/🦀️.rs`, dev-deps `editor-panels` and `serde_json`, `documents` rows in the cases JSON, one added case in `🟦️.test.ts`.

## 24 December, lane `examples` (second pass)

brochure (6 pages, 45 page frames), poster (1, 14) and performance (20, 200) are written to `A/🖼️assets`, listed and wired; the site opens `brochure`. `examples-unfinished/build-examples.mjs` wrote them from the drafts and estimates text fit; rerunning it overwrites the canonical assets.
`📚️examples/🧪️tests/🟦️.test.ts`: 18 pass. No Rust compiled or run; assets are not yet canonical.

### Canonicalise

`SEMIO_LAYOUT_EXAMPLES_OUT=<folder> repo --language=en cargo --store=shared --configuration=prototype -- test --manifest-path '<L>/Cargo.toml' -p semio-s-artifact-layout-layout-examples -- canonical_examples`

Copy each `<folder>/<id>.dsl.semio` over `A/🖼️assets/<emoji id>/🗣️.dsl.semio` (`demo` 🎬️, `linked-asset` 🔗️, `brochure` 📖️, `poster` 🪧️, `performance` 🏋️), then run the crate without the filter.

Generated files still list the old examples: `🌎️hub/🧩️compositions/📏️layout/🧩️component/🔣️.json` and `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated`.
