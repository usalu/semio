# Save reliability (2026-12-23)

Paths are relative to `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf`. `R` = `🏅️standards/7️⃣1.7/🪆️subsets/🧱️base`, `E` = `R/✏️editor`, `N` = `E/💾️native-save`.

## What changed

### Incremental save lost the original bytes (root causes)
- A title edit now also restates the XMP packet; the appended route refused any catalog change and silently rewrote the file. `N/🧷️increment.rs` now appends the changed catalog entries and metadata stream and re-reads them before accepting.
- A signed file was refused because the page stubs lacked the annotations a form widget is addressed by (same file, `places_widgets`).
- The "Save not done in 32768 turns" failure of the thesis was that compact rewrite of a large file: after the fix the media-in thesis test passes.

### A rewrite is announced, never silent
- When the appended route declines for an opened, unsigned file, the first Save writes nothing and fails with `stdio.pdf.save-rewrites-pages`, `-document` or `-original` (English and German). Saving the same document state again performs the rewrite. Signed files are never rewritten.
- Files: `N/🧱️program.rs`, `E/🧭️save-cause/🦀️.rs`, `E/📄️document/🚨️faults/🦀️.rs`.
- This changes behaviour for page insert, delete and reorder of opened files: they now need a second Save.

### Retained-content notice (R6)
- The inspector of an opened document says (English and German) that a save keeps removed content, and names the "Remove hidden information" route; signed documents are told that this needs "Remove Signatures" first and invalidates them. `E/🖼️page/🎬️actions/🦀️.rs`, `E/🖼️page/🪟️windows/🦀️.rs`.

### Persistent custody
- New `R/🚪️io/📥️import/🗃️original-custody/💽️disk/🦀️.rs`: content-addressed (SHA-256), verified on load, bounded, unreferenced blobs collected, encrypted files never written. Enabled by `SEMIO_PDF_CUSTODY_DIRECTORY`.

### 1.4 `replace-page-text`
- Both 1.4 deserializers now decode losslessly, so untouched text runs survive (`🏅️standards/4️⃣1.4/…`, fixture `🧪️run-preservation.json`). The stale thesis pack asset was regenerated with `SEMIO_UPDATE_GOLDEN=1`.

### Smaller items
- AES round tables are constants (`R/🔨️modules/🔐️encryption/🦀️.rs`); the inverse S-box was rebuilt for every block.
- The lopdf oracle now authenticates with the sanitized password (`R/🔮️oracles/🦀️.rs`): lopdf 0.44 derives the revision ≤4 key from raw UTF-8 and misread non-ASCII passwords.
- `📖️pdf/Cargo.lock` was updated for the `png` dev-dependency another agent added.

## Test results

Round `r1` (logs `🗑️generated/cargo/r1-*.log`), one crate per gated run, name-filtered:

| Crate (suffix) | Result |
| --- | --- |
| native-save-original-tests | 19 passed, 0 failed |
| pdf17-save-route-tests | 3 passed, 0 failed |
| conformance-support | 2 passed (thesis pack, run preservation) |
| pdf17-media-in-tests | 5 passed, 0 failed (thesis saves incrementally) |
| page-editor-tests | 1 passed (retained-content notice) |
| pdf17-registered-edit-tests | 3 passed, 4 failed |

The unfiltered original-save test binary of that build was then run one test at a time: every test that finished before it was stopped exited 0.

The four registered-edit failures:
- outlines, institution diagram, thesis: the assertions did not expect the XMP packet a title edit now restates or adds. Assertions updated to require exactly that change. **Not run since.**
- type3 fonts: the saved file does not keep the original bytes as a prefix. **Open**; a temporary `DEBUGDIFF` line in `E/🧪️tests/🔬️unit/🧰️harness/🦀️.rs` (`assert_appended`) prints the first differing offset and must be removed afterwards.

Changed after `r1` and **not yet compiled or run**: those assertions, the wrong-password assertions, the test teardown loop below, and agent ad0ee17990c198502's JBIG2 globals hoist with its tests.

Round `r2` compiled the product crates (including the JBIG2 hoist) but not the registered-edit test unit: it needs about 6.3 GB and was refused for memory on every retry. No test of `r2` ran.

Round `r3` replaces it and is queued: a temporary Type 3 reproducer (`debug_type3_append` at the end of the original-save tests, to be removed), then registered-edit, original-save, save-route and the fault-notice test.

### Teardown polling
Product code was read for the pattern that slowed the tests: the Save job derives completion from `terminal_is_empty()` (`N/🧾️job.rs`), not from a `Complete` step of the program close. Not found in product code.

### Decided, not started
- Page insert, delete, reorder, rotate and duplicate must append (rotation already does). Plan: reuse the page matching of `Graft::graft_pages` in the appended route, restating the page tree; signed files follow their permissions.
- Hosts grant custody storage: local-only, per plugin and user, bounded, cleared with local user data; framework batch only after the editor is served, and no growth of replication-history, reactor-turn, document-media or decl-surface.

### Speed
Slowest original-save tests (unoptimised build, one at a time): both passwords through save and rewrite 550 s, full rewrite of fax/JBIG2 files 178 s, encrypted save read by both readers 152 s. Every driven save cost about 40 s whatever the file size (2 pages unchanged: 38 s; 1600 pages: 38 s). Cause by code reading and sampling: the test's teardown loop waited for a `Complete` step after the close was already empty and so ran all 4,194,304 turns. It now stops when the close is empty, as the other helpers do. This was test cost, not product save time; the gain is not yet measured.

## Not done or not verified

- The disk custody is inert in the shipped wasm hosts: no host grants the plugin storage yet (decided above, not implemented).
- An unsigned file whose original is gone is announced and can then be rewritten; the original bytes are not recoverable.
- The retained-content notice is a standing inspector line, not a prompt at save time. `ArtifactEditor::handle()`'s signed-document notice appears unreachable from the retained tool path (read from code, not tested).
- A Save that carries a JBIG2 globals change inside an appended row is not covered (agent ad0ee17990c198502's note).
- Save timings are from unoptimised test builds; a release or wasm build was not measured. No browser test was run by this agent.

## Update: crate split, failures, page appending

**native-save split** (4241 active lines, limit 4000). Sources stay in place; no behaviour change; `object_capacity` became `pub`.

| crate | directory under `💾️native-save` | lines / bytes |
|---|---|---|
| `…-native-save` (factory, producer, program, job, close, page, window) | `📦️packages` | 1540 / 84 080 |
| `…-native-save-graph` (quote, writer, flate, proof, graft, graph, sealed) | `🕸️graph` | 1874 / 94 511 |
| `…-native-save-append` (original-tail, increment) | `🧷️append` | 829 / 47 612 |

The first version of `native-save/📦️packages/🦀️rust/Cargo.toml` had two wrong relative paths, which made every gate run fail for a few minutes; corrected. The registered-edit test crate compiled and ran against the split. `Cargo.toml` members and `Cargo.lock` are now owned by ae691c3fb6f8079f1.

**Type 3.** Passes in the full registered-edit run (`pdf-saves`, 39/4) and in the filtered pair (`carve-thesis`), so it does not depend on order. Why it failed in r1 is **not established**: the append sources did not change between r1 and `pdf-saves`, while lift/lower font-resource and import sources (other agents) did. The debug test and the DEBUGDIFF line are removed.

**Thesis close failure (harness:1046).** Not the teardown loop. The harness issued no new event stock between open, edit and Save, so all three counted as one initiating event: 533 254 105 bytes copied against a 528 482 304 ceiling (open alone 488 480 695). The round-trip law now issues a stock before the edit and before the Save, as separate host events. Result: see `r4-thesis`. Open: a single open already uses 92 % of one event's copy stock on this 6.3 MB file (77 × file size).

**Page-operation appending:** design and fixtures in `page-operation-appending/`; not implemented.
