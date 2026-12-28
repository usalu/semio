# Table source mount recheck

On 28 December 2026 the live `window-kits/📊️table/🦀️.rs` declares `frozen-axis.rs` and `indexed-cells.rs`. Both files exist, as do the two test modules and their TSV inputs. The previous managed release failure named `frozen_axis` as unresolved on a historical held source snapshot.

The repository’s `readRustSourceClosureV1` accepted the live table entry for `wasm32-wasip2` with and without the `test` configuration. The production view resolved three source files, 49,567 bytes and 827 active lines. The test view resolved five source files and two embedded fixtures, 52,139 source bytes and 876 active lines. Command run `20261228T033942625Z-54839-t2ez5o` exited 0. This verifies the table module’s current source closure. A fresh complete target-specific managed build is still needed to verify the whole release closure.

No source changes were needed for this historical mount failure.
