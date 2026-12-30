# 🖨️ PDF and PNG drawing codecs: text

## Rust verdict
Awaiting a verdict. Nothing below has been compiled or run; every fleet attempt was refused before running, then stopped on request.

Test files to run:
- `…/📤️export/🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.7/✳️any/🧪️tests/🔬️unit/🦀️.rs` (crate `semio-s-artifact-stdio-semio-drawing-pdf-export`)
- `…/📤️export/🧵️serializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🧪️tests/🔬️unit/🦀️.rs` (run by crate `semio-s-artifact-stdio-semio-drawing-export`)

## Where the code is
The drawing codecs are not in `🗿️artifacts/{📖️pdf,📷️png}` (no drawing code there). They are the leaves under
`✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📤️export/🧵️serializers/🗿️artifacts/{📖️pdf,📷️png}`.

## Crates changed
- `semio-s-artifact-stdio-semio-drawing-png-export`: new module `🔤️text/🦀️.rs`, text painting, typed refusal (en+de).
- `semio-s-artifact-stdio-semio-drawing-pdf-export`: text family, size, transform and line breaks; refusals.
- `semio-s-artifact-stdio-semio-drawing-export`: dev-dependencies and tests only.
- `🧿️semio/Cargo.toml`: five `semio-framework-2d*` workspace entries. `Cargo.lock` was not edited; cargo has to add the new edges.

## Behaviour (intended)
- Text: engine font runs (`◻️2d/📝️text`) give glyph outlines, painted like a `Path`. No family means Anta, no size means 12.
- PDF: shipped families are outlines plus an invisible Helvetica layer (Latin-1 lines only) for search. Helvetica, Times and Courier names are real text.
- Refusals: canvas size, non-finite paint, unknown family, non-numeric size, missing glyph, unpaintable image (PDF refuses every image), text engine failure.

## Not done
- Dash, cap, join, clip: `DrawStyle` and `DrawNode` carry none, so no serializer can write them. The drawing schema, the scene importer and the SVG leaf have to grow first.
- The invisible search layer uses Helvetica advances, so text selection boxes do not match the glyphs exactly.
- No progress or cancellation in either painter.

## Tests
Fixtures: `📷️png/🔖️1.2/✳️any/🧪️tests/🧫️fixtures/🔣️.json`. Oracles: resvg (PNG, over the same font bytes), hayro (PDF).
The tests were not run before the fix, so no failing-first evidence exists.

## Restoring without git
Copy each `codecs-prechange/<name>.before` (content of `HEAD`, equal to the index when saved) over its file, and delete the two new files.

| Name | File, relative to `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📤️export` |
|---|---|
| `png-lib` | `🧵️serializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🦀️.rs` |
| `pdf-lib` | `🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.7/✳️any/🦀️.rs` |
| `png-test` | `🧵️serializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🧪️tests/🔬️unit/🦀️.rs` |
| `pdf-test` | `🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.7/✳️any/🧪️tests/🔬️unit/🦀️.rs` |
| `png-manifest` | `🧵️serializers/🗿️artifacts/📷️png/📦️packages/🦀️rust/Cargo.toml` |
| `pdf-manifest` | `🧵️serializers/🗿️artifacts/📖️pdf/📦️packages/🦀️rust/Cargo.toml` |
| `export-manifest` | `📦️packages/🦀️rust/Cargo.toml` |
| `semio-workspace` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/Cargo.toml` (if others have edited it since, only remove the five `semio-framework-2d-*` entries) |

New files: `…/📷️png/🔖️1.2/✳️any/🔤️text/🦀️.rs` and `…/📷️png/🔖️1.2/✳️any/🧪️tests/🧫️fixtures/🔣️.json`.

`resvg` and `hayro` are dev-dependencies only.

## Lock files
`stale-locks.py . 60` (read-only) lists about 30 stale `Cargo.lock` files for the png-export and pdf-export crates. None was refreshed. Manifests were last saved at 14:49 to 14:50.
