# Draw authored traversal work accounting

The [guarded Draw stage](🗑️generated/draw-trace-funded-preorder-dec12.zip) changes the raster selector's authored preorder. A frame records the exact paid cost of reaching its enclosing Group and the native paged-list quote for its next child. A node turn reserves that path plus one transition unit before reborrowing any snapshot node. The traversal reconciles the actual path work against the quote. Closing a Group and finishing an empty level each cost one work unit. Each step retains the same authored ordinal, sibling, visibility and subtree-end contract.

The staged archive has SHA-256 `054c47dbecce3d8122fe7c5bf71ec30481f4dce11b717f2337aac424d8d89d61`.

## Verification

- The [fixture recipe](draw-funded-preorder-dec12.json) produced 133 native snapshot nodes, with hidden Groups and wide paged sibling lists. SQLite's recursive query independently calculated preorder and inherited visibility. The Rust probe also measured actual per-path work with the native list API and found a maximum of 19 work units in this fixture.
- At each one-unit-short grant the probe observed zero recorded work and zero retained copies. At an exact grant the probe observed the expected node, order, visibility, metadata and measured charge. A zero-work completion check also left its receipt untouched. The earlier assembled stage failed on the first denied read because it charged one unit.
- The [combined rerun](test-draw-funded-preorder-scene-dec12.py) used the newly staged preorder in the actual selector and passed its roster into staged scene preparation through a borrowed source. Preparation passed at grants 1, 7 and 4096. The hidden Trace required by the Boolean was retained. The unrelated hidden Trace and hidden Image were omitted. Funded retirement completed.
- The full staged scene, paint and mounted crate sources passed native no-codegen checks with the cached dependencies. Those checks do not prove browser execution or final Boolean SVG geometry.

## Scope and reconciliation

The traversal needs enough work in one turn to cover its full source path. Later ordinal-to-layer and Boolean edge reads still need exact source quotes and bounded resumptions. The selector in the combined rerun used ample work, so the small grants above apply to preparation.

The [base capture](🗑️generated/preorder-coordinator-bases.zip) checked all 11 paths against the current local tree, the latest captured coordinator snapshot and 31,370 subsequent journal events. All local bases match the stage. The captured coordinator differs on four bases. It contains a different scene-preparation body and lacks three of this replica's mounted source paths. The stage remains derived from the exact local bases. No live source was edited from retired g1-m10.

The [independent PNG cursor proof](paged-byte-owned-work-denial-dec12.md) also passed. It compiled the actual native list source with the staged cursor and restored all bytes and the original first allocation address at 127 cancellation cuts with one-unit grants. The URI exporter still needs to integrate the cursor and aggregate its wider turns.
