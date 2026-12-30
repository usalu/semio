# 🧊️ kernel3d session log

Nothing is listed as passed unless it ran. Scratch copy of stack B: `python3 kernel3d-overlay.py <empty folder> [<patch>...]` from the repo root.

## 2026-12-23 20:35–20:50
- Stack A native tests: none has a verdict yet.
  - T26 on the fleet (`kernel3d-t26-fleet.sh`, one test file per run because `test-file` takes one path; log `🗑️generated/kernel3d-t26-fleet.log`): first run 20261223T193836577Z-27136-4w6fdr refused (two paths), then every worker declined for memory or headroom.
  - T26 handed to the local queue as well; no `one-local-cargo.py run` is running since the reboot (parent's runner).
- `apply-b.sh --check`: fails at 2D patch `b5-vector-faults` (patch 15 of 38; reported to gen2d). Without it 37 patches pass.
- Stack B kernel entries 185–197: read-only compile check handed to four helpers.

## 2026-12-23 20:55, step 2 (compile proof by reading; nothing compiled)
- Stack B kernel patches 185, 186, 187, 188, 189, 189b, 190b, 191, 192, 193, 194, 195, 196, 197: no compile fault found by reading.
  - Fixed: 191 and 192 no longer applied after `🧭️modelling/🍰️slicing/🦀️.rs` changed in the live tree at 20:44 (someone else's height cap); rebased, the cap is kept.
  - Unsettled: `Send` of `BooleanJob`, `BrepQueryJob`, `BrepBooleanJob` inferred only; `pub type BooleanStage = BooleanJob` (185) is an alias the engine still uses (to remove after landing).
- Stack D holds only `d2-3d-replay-rules`, which touches no kernel code.
- Dry run: blocked at 2D `c1b-content-crate` (root `Cargo.toml` rewritten 20:49; gen2d told).
- Orphan sources in the kernel (no `mod`/`#[path]` reaches them): `⚙️engine/🔍️intersection-evaluation-and-measure/🦀️.rs` (old copy of the session file, dated 18:32), `🔀️boolean/📏️aabb-math-and-stage/🦀️.rs`, `🧠️native-registry/🔩️screw/🦀️.rs`, `🎯️planar-closest/⧄️spline-chart.rs`, tests `🧵️threaded-bore.rs`, `🔺️cone-uv`, `🌳️broadphase`. Not deleted yet.
- Parent rule (via gen2d, 2026-12-23): no member-only hunks in the root, framework, ✏️s or hub Cargo.toml; a new workspace member is a row in T/stack-members.txt.

## 2026-12-23 21:2x
- Removed again: 44 superseded kernel sources another machine restored at 18:32 (byte-identical to HEAD, reached by no module tree, read by nothing; list in `kernel3d-removed-copies.txt`). Haiku audits that cited them are wrong on those lines (e.g. booleans do NOT skip unsolved face pairs: `🧵️stitch/🖇️imprint-face-pairs/🦀️.rs:19` returns an error).
- Parent: native tests run on A+B. Merged order (68 steps): `kernel3d-tests-a-b.md`. Patches 185–197 frozen unless the parent says otherwise.
- Ranked gap table written: `kernel3d-production-gaps.md`. Stack K (`generation3d-next/apply-k.sh`, after D) created for gap fixes; dry run of B+C+D(+K empty) passed, 68 patches.
- Helpers on K: 200/201 (variable-fillet notice, blend clamp), 202 (point loops, spline counts), 203 (tessellation notices). Base overlay: scratchpad `bcd/post` (rebuild with `kernel3d-overlay.py`).
- Parent 21:3x: 44-file deletion declared intended to the replica (they restore automatically; if they return, tell the parent, do not delete again). c1/c1b/c3 left stack B (no semio-framework-content); merged test order corrected. Gap fixes go first into stack E (apply-e.sh, 3d:200+), apply-k.sh removed. Order: section 1, 2.1, 2.2, 2.6, 2.8, 2.3, 2.4, then 5.2, 5.3, 5.1, 5.4, 5.6.
- Gap fixes written, uncompiled, unrun: 200 (variable fillet notice), 201 (circular-edge blend clamp), 203 (tessellation notices for export/fromBrep; preview tessellate still silent), 204 (coincident/tangent supports). Stack E dry run: 200–204 pass; it stops at gen3d's 435.
- Took content-reference step 6 parsers from gen3d: `205-chunked-decoders` (stack E).
- 21:36: fleet loop for T26 on A stopped (no verdict in 2 h; superseded by the parent's A+B run).
- 202 written (doubled points, spline control reduction, warped loops -> triangle shell), uncompiled. Open from it: generation3d's own widget checks still refuse these inputs; a triangulated shell is not a face (extrude/offset refuse it); least certain to compile: the ear-clipping job. A constructor law row `flat helix clockwise over three turns` fails in the TS check with and without 202 (to investigate).
- A helper ran `rustfmt +nightly`, which made rustup install toolchain `nightly-aarch64-apple-darwin` unasked; left in place (remove: `rustup toolchain uninstall nightly`).
- 22:0x after the limit reset: 200,201,202,204,205 apply in order; 203 needs a rebase (gen3d's GLB merge), given to the resumed compile reader. Helpers on 206 (offset topology) and 207 (curvature, principal axes).
- 206/207 helpers stopped before delivering (user rule: finish 200-205 compile check, then stop until B is compiled, tested, landed).

## Handover (2026-12-23 22:3x), waiting for stack B
- Compile check of 200–205 by a second reader done (nothing compiled): faults fixed in 202, 203, 204; all six apply in order with `patch -p1 -F0` on a B–D overlay. `apply-e.sh --check` itself stops earlier at 2D `18-dxf-import`.
- **205 is held (out of apply-e):** it puts `semio-s-artifact-stdio-step-geometry` at 4251 and `semio-framework-mesh-engine` at 4231 lines (limit 4000). Needs a crate split with new lock entries before it can land.
- T26-on-A job 204149-63068 removed from the queue (replaced by `kernel3d-tests-a-b.md`). No native test verdict exists yet.
- Next work: compile faults of stack B and native test results. After B lands: split for 205, then gap rows 2.8, 5.2, 5.3, 5.1, 5.4, 5.6; grant measurements and benchmarks once brep tests are green.
- 23 Dec late: gen3d's brep-curve oracle failure was stale oracle code (helix built as 32-segment wire; line tangent compared to the raw difference). Fixed live in the two test files; one-local-run: 10 pass, 0 fail.
