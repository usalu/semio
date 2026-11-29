# Fix 3b: fixture number and line-ending drift

## Root cause
- Mutation kit `bless` (`✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🧰️kit/🦀️.rs`, old lines 82-85): under `BIM_BLESS=1` it rewrote every applied case's `after` and `diff` unconditionally (parse produced text, `to_string_pretty`, write LF). No writer changed: `git diff HEAD` on the kit, the framework JSON pack (`🧰️framework/🔨️modules/🎒️pack/🔤️json`) and its float writer is empty; the float writer (`🎯️float-writer/🦀️.rs:27-28,72`) has emitted `0.0` for f64 since 2026-11-06. The committed fixtures simply held integer tokens (handwritten or from an older bless) for fields that are f64 in the DSL value model. Unconditional rewrite exposed that difference as 219 mutation files (202 `diff`, 17 `after` snapshots) and, because the write also normalised CRLF to LF, mixed or changed line endings.
- Element-solids test (`✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧊️element-solids/🧪️tests/🔬️unit/🦀️.rs:177-180`, old): `bless` rewrote the file tail with LF while the head stayed CRLF (arc-window, straight-openings, room-joins). The earlier audit's "int to float" note for these three was wrong: their change was line endings only (`meshes` was `{}` both times).

## Canonical rule
- Schema: the fields are `"type": "number"` (e.g. `base_offset`, `lock`, `offset` in `🧬️schema/🔣️.json`), so `0` and `0.0` are the same valid value. JSON has no int/float distinction; TypeScript `JSON.stringify(0.0)` writes `0` and Python `json.dumps` writes `0.0`, so a cross-language canonical form cannot rely on the token. The Python oracle (`🧪️tests/🏙️mutate-model-1-any/🐍️.py:46-57`, `normal`) and the Rust `json()`/`normalise` already compare by numeric value.
- Rule: fixtures are compared by value; bless must not rewrite a file whose parsed content is unchanged; when it must write, integral numbers are written as integer tokens (the committed corpus form, the form every twin reads and writes identically) and lines end in LF. The committed form satisfies this; the framework float writer stays as is (it preserves the float marker in the DSL value round trip, which other tests rely on).

## Files changed
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🧰️kit/🦀️.rs`: new `integral`; `bless` returns early when `json(committed) == json(produced)`, otherwise writes integral numbers as integers with LF.
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧊️element-solids/🧪️tests/🔬️unit/🦀️.rs`: `bless` takes the parsed document, returns early when `document["meshes"] == meshes`, normalises CRLF to LF before writing.
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/restore-mutation-fixtures.sh` (new): restore script.

## Restored
- 222 fixtures (219 mutation files plus arc-window, straight-openings, room-joins) written back to the exact bytes of `git show HEAD:<path>`; before each overwrite the parsed JSON was compared (numbers as f64) and equal. Skipped: none. After the run `git diff HEAD` is empty under `🧬️mutations` and for those three; only `frame-tilt-joins` still differs (legitimate bless of the diagonal flip).
- Deviation from the brief: bytes were restored exactly as in HEAD (CRLF kept in the files that had it) instead of LF-normalised. A first pass with LF produced whole-file diffs for 22 CRLF files (`attr/-text`, no git normalisation), so the script was changed and rerun. The CRLF in HEAD for these files is a pre-existing repo inconsistency against `.gitattributes`; I did not touch it.

## Unverified
- No Rust build was run: the two Rust edits are checked by reading only. A bless cycle plus a non-bless cycle must confirm zero drift on these files.
- Did not verify the TypeScript twins: no TS/Python reader of these fixtures writes them (only the Python oracle reads, number-agnostic).
- 17 `after` snapshots were restored on the same int/float-only evidence; if a real mutation change was intended there, bless will rewrite them on semantic drift only.
