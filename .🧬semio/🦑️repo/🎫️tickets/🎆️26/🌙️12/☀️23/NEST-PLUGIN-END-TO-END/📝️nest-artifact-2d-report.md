# 🪺️ `s.nest.nest2d` artifact report (2026-12-24)

`$N` = `✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d`, `$A` = `$N/🏅️standards/🔖️1/🪆️subsets/✳️any`. Detail: [editor](📝️nest-artifact-2d-editor-report.md), [interchange](📝️nest-artifact-2d-interchange-report.md).

## Works, with evidence
| Claim | Command | Result |
|---|---|---|
| All crates compile natively, editor, tool and viewer included | `nest-locked.sh build --keep-going --workspace --manifest-path $N/Cargo.toml` | exit 0, 4m30s (last round) |
| TypeScript scene, example and schema suites | `bun test` on the 6 suites under `$A` | 41 pass, 0 fail |
| Python oracles: mutations, scene, config, transient, presence, interchange | `python3 🐍️.py` in each test folder | all exit 0 |

Compiling proves types only: no Rust test and no runtime behaviour of this artifact has run.

## Written
Schema (snapshot, validation, diff, 13 mutations with inverses and conflict paths), text, binary and sqlite codecs, SVG, DXF, CSV and report interchange, editor with layout, parts, stock and report windows, nest, transform, pin, add-part, add-stock and measure tools, viewer, live retargetable nesting run, English and German, three examples.

## Not yet verified
1. Rust tests: `nest-locked.sh test --no-run --workspace ...`, then run the binaries. Queue paused for the Remodel browser build.
2. wasm32-wasip2 component build (nest-integration owns the queue slot first).
3. `repo run @semio-tech/nest-2d:test`.
4. Browser path: load an example, start, watch, drag, pin, accept, undo.

## Missing
- No TypeScript sqlite projection; TypeScript io leaves only name the channels.
- Only `.grammar.semio` and `.protocol.semio` sidecars (no g4, ebnf, abnf, ksy, spicy).
- No sqlite corruption or cancellation laws as deep as the wfc2d ones; no rejected vector for every mutation kind.
- The Rust third-party interchange oracle crate has never been compiled.

## Outside nest
`NativeReceiver::forwards_child` and `field_nests` are stand-ins added by the lead for another team's half-published change.
