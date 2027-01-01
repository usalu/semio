# Outline keyboard search and release watcher recovery

## Keyboard interaction

The shared canvas outline accepts typed prefixes on the current page. Rapid repeated letters cycle through matches, further letters refine the prefix, and a pause starts a new search. Matching uses the UI locale and accepts accents from either the label or the typed input. Search moves the listbox active descendant and leaves the document selection in place until the user chooses the item. Modifier shortcuts and IME composition retain their own handling.

- The shared source change preserves the current pointer-focus behavior. Its verified file digest is `1415fe117e363fff9f0589252a63f31067074dff92c47f7e4fdf2fe14bb48175`, and the [shared-source review](bim-outline-typeahead-shared-review.json) records the exact preimage.
- The [frozen-candidate review](bim-outline-typeahead-review.json) carries the same feature with a different audited preimage. Its manifest digest is `5cf6ce67e0519161e09fc7861e065520d40e738613c39a4ab03ee066355453e0`. The sealed 76-row validation selection does not include this follow-up.
- The [keyboard tests](bim-outline-typeahead.test.ts) rendered the listbox with React and JSDOM, drove active-descendant navigation and selection, and checked accent folding against ICU collation. Applied working-tree run `20261231T182134151Z-35318-3y6a26` passed 2 tests and 28 assertions. The mixed-outline regression run `20261231T182120335Z-33137-z69y7u` passed 4 tests and 30 assertions for keyed and pointer selection, paging and the schema variants. Real-browser and assistive-technology verification remain pending.

## Release watchers

At 18:21 UTC the old artifact observer was confirmed abandoned and its evidence observer had terminated after losing that exact process. Both ownership directories were absent, and the original resolver, verifier, freeze anchor and append-once selection were intact. No candidate source receipt existed. The replacement observers use the same verified anchor and selection.

| Role | Current run |
| --- | --- |
| Native resolver | `20261231T160934492Z-52946-eoa579` |
| Native verification | `20261231T161052548Z-55134-vdpc9z` |
| Source and package | `20261231T182209112Z-41776-3yxfzt` |
| Packaged evidence | `20261231T182213530Z-42669-cf07xh` |

All four wrappers and the two new watcher owners passed a live process check in run `20261231T182222658Z-44278-yuqt2i`. The native resolver was at framework lock 247 of 254, waiting for host admission. The repository reported active swap pressure and no lease cycle. Pages still had release descriptor `4064e1a5e144c07498fbaa7794eed5c209fbae519c459a2f0e556d3738a1d17a`. The packaged candidate and end-to-end acceptance are pending.

## Section request ownership audit

The request remains shared by the queue and the typed command. Any alias can be the last owner of its strings and configuration. Closing only the command alias would miss queue replacement, invalidation and full owner close. The Section configuration already has controlled clone and retirement traits. Last-reference metering still needs consistent ownership at all alias endpoints and a scalar retirement representation for the shared cancellation flag.

## Grid payload cleanup follow-up

The [grid cell review](bim-grid-cell-retirement-review.json) and [Section close driver](bim-section-grid-cell-driver-review.json) extend the 82-row source review without changing the sealed validation selection. The cancelled Section command closes the numeric grid vectors, admits one ordered cell payload at a time through the same retained-work frame, and keeps the selected cell and cursor on admission refusal. The Section receipt accounts for the receiving frame and the cell cursor update. Empty native map nodes remain resident until the grid itself is dropped.

The 83-row `🗑️generated/bim-keyboard-and-grid-cell-followup-exact.json` has SHA-256 `10d2263c5700e2efb1f1418fd7d56e0ae014fb0922b4bd9d3bf65369e9974f31`. Ancestry run `20261231T182443045Z-71543-f6fjb3` verified 38 layered replacements, 13 frozen replacements and 32 additions with no mismatches. Grid run `20261231T182443062Z-71544-k8w1a8` passed three checks and 32 assertions using SQLite, Rust syntax parsing and the exact source records. Native Rust type checking and execution, physical map-node retirement and published grid cleanup remain pending.

The working-tree renderer's canonical suite now includes the language-neutral keyboard fixture. Run `20261231T182454172Z-73971-8wbygu` passed all nine renderer tests. The follow-up candidate combines the keyboard runtime source with the staged Section cleanup. Its keyboard tests also run against the same source fixture through the separate ticket harness.

Run `20261231T182503895Z-76103-jxpl4a` confirmed that the restarted observers and both native upstream jobs were still running at 18:25 UTC. The framework lock remained at 247 of 254, and the previous Pages release was still installed.
