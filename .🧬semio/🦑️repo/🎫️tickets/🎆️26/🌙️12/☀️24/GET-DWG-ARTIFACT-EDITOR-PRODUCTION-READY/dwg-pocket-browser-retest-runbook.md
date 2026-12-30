# Retained packed-site browser retest matrix

Use only after an actual retained packed preview exists. Serve its retained directory through the repository static-site owner, which prints the loopback origin:

`repo './🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📜️script.ts' static-site serve '<retained-preview-directory>' 0`

The finite launcher's private candidate is removed after proof. A successful retained proof reports “Browser-proven DWG preview: …/v”; use that actual directory, not an assumed location. A served page is not by itself a verified or published release.

For independent browser-only diagnosis, from the repository root set SEMIO_DWG_BROWSER_ORIGIN to the printed loopback origin and run the existing suite through the repo owner:

`SEMIO_DWG_BROWSER_ORIGIN='<origin>' repo tools exec --light bun -- test --test-name-pattern '<pattern>' './✏️s/🧑‍💻dev/🎭️variants/🖊️stdio-dwg/🧪️tests/🌐️native-browser/🟦️.test.ts'`

| Pattern | Required inputs | What it exercises |
| --- | --- | --- |
| `^DWG native file fixture\.dwg ` | Packed origin | Browser makes a seed, draws a second line, saves, closes and reopens. Optional SEMIO_DWG_ROUND_TRIP_DIR retains seed.dwg, edited.dwg and reopened.png. |
| `^DWG native file architectural\.dwg ` | Packed origin and checked-in architectural.dwg | Opens the real sample, checks unchanged-save bytes, edits and reopens; optional handoff retains architectural-edited.dwg. |
| `^DWG keyboard` | Packed origin | Keyboard point entry/save/reopen and English/German keyboard selection cases; optional handoff retains keyboard seed/edit. |
| `^cancelling native DWG transfer` | Packed origin and checked-in architectural.dwg | Cancels a deliberately held picked-file read and verifies the current canvas stays. It does not prove cancellation inside physical decoding. |
| `^DWG with unloaded proxy graphics` | Packed origin plus SEMIO_DWG_UNSUPPORTED_INPUT pointing to an already retained typed-graphic.dwg | Checks unchanged byte save and refusal after edit. Without the variable it is skipped; never count a skip as a pass. |

The string patterns above are shell single-quoted: the actual regular expression uses one backslash before each literal dot. The browser cases run with the repository-qualified browser and check their own availability. An ad hoc direct run does not create the stage verifier’s nonce-bound visual receipt or independently check saved entity geometry; keep any desired handoff under the ticket’s generated directory and record its actual asset identity.

The complete strict path remains verify-dwg-origin.mjs → verify-dwg-fixtures.mjs: it first runs the two named browser file cases, then invokes managed `repo test-rust --no-merge --` with the three full export-test selectors `extended_tests::ac1024_opaque_entity_retains_graphic_presence`, `extended_tests::ac1024_graphic_bll_respects_the_main_stream_boundary`, and `extended_tests::browser_typed_graphic_fixture` under `semio_s_artifact_stdio_dwg_write::standards::v_ac1024::subsets::any::io::export::component::`. The last produces typed-graphic.dwg. It then runs the remaining browser cases and a second managed Rust test, `acadrust_oracle_tests::browser_round_trip_preserves_lines_and_adds_one` under the same prefix; that consumes all browser handoff files and emits acadrust-verified. Those Cargo owners require their own managed admission even if the packed site and proxy input are retained. The stage additionally binds visual receipt and verifies the packed preview before retention; browser-only retesting does not replace those gates.

No site, Chromium, native test or build was launched for this runbook.
