# Final CAD responsive and preview gates

## Retained browser evidence

- **Desktop and phone controls.** Matching renderer release `0c8fd3e76379` and index SHA `e5e5dc1f5ed01461c1df3851040dd4dbfbe7bafef4f970bf111f0f8580912d58` passed trusted desktop mouse (`20261226T180606248Z-61409-g089n2`) and phone portrait touch (`20261226T180328999Z-53989-s1q0ef`). Utilities, Search, Line and the first viewport pick worked. Both witnesses preserved all 15 object IDs. Phone pane controls were 44 CSS px high. [Responsive evidence](cad-responsive-browser-dec26.md)
- **Transient geometry and history.** The installed checkout's real Chromium run `20261226T151055316Z-54580-t7tvi5` booted with 15 objects. A Box preview changed after pointer movement and cleared on Escape without changing those IDs. Commit, undo, redo and reload preserved exact identities. Its logged 124 ms came from the driver's polling loop on that run. It is an observed witness, without a frame-rate or input-latency guarantee. [Installed-checkout evidence](production-readiness-dec26.md)
- **Broader historical coverage.** The recorded December 9 host run covered Box, Move, building Column and energy Wall with preview, commit and undo in English and German. That run reused an intentionally retained host. The 305d Line angle, Sphere diameter, plane picks and Inspector selection are separate newer diagnostic evidence. Neither host result establishes the current candidate's preview behavior. [Broader historical witness](cad-host-qualification.md)

## Pending on the exact native stage

Use the final packed stage directory, its manifest release ID and the independently attested linked guest SHA. Run these sequentially after Cargo releases the host.

1. Admit the static bytes with `repo tools exec --light bun -- "$ticket/cad-release-workflows-dec26.mjs" "$stage" "$release" --core-sha256="$guest_sha" --static-only`. The driver checks the manifest, application document storage, entry, packed part hashes, and the intended CAD core. Omit `--static-only` for the separate real save, New, reopen and reload workflow.
2. Run `SEMIO_LANGUAGE=en repo capacity run --memory=2200 --cpu=2 -- repo tools exec --light bun -- "$ticket/cad-responsive-browser-dec26.mjs" "$stage" "$release"`. Use the default two profiles. `--desktop-only` explicitly skips phone. The driver serves the stage and records the index digest. Check both cases pass with the expected mouse or touch type, a real Shape viewport pick, stable object IDs and no recorded faults.
3. Use the same verified stage on the native loopback static host. The OS-dev script route is `static-site serve <folder> [port]`, with `0` for an ephemeral port. In the following line use the origin printed by that read-only host. Run `SEMIO_LANGUAGE=en repo capacity run --memory=2200 --cpu=2 -- repo tools exec --light bun -- "$ticket/production/preview-commit-run.mjs" "$origin/"`. The driver takes only the URL. Its aggregate equivalent is `ONLY=preview repo tools exec --light bun -- "$ticket/production/accept.mjs" "$origin/"`. Require the actual transient-change, Escape and exact-history verdicts. Treat this as a Box smoke test. Hosted openings, solid-result preview, cancellation under load and p95 interaction latency still have no witness from this command.

`$ticket` is this ticket's directory relative to the repository root, prefixed with `./`. Both Chromium drivers honor `CAD_BROWSER_CHANNEL` and use the registered Chrome channel on macOS.

## Concrete harness sensitivities

- The responsive gate finds pane toggles by slot and admits the nested desktop grip in the accessibility name. It still uses English accessible Search and Line text. Its anchored Line regex ends at whitespace and selects the first matching option. A new search item such as `Line Extension` could match. The gate's strongest confirmation today is the authored start- and end-point prompt sequence.
- The Box preview gate assumes the default `Shift+B` shortcut and three historical reference coordinates. The shared helper only remaps those reference points at 1,400 × 900 with four measured viewports, and does not check the top hit at those points. A chrome overlap can fail the test before CAD receives input. Its preview predicate accepts any non-label item with `role=preview` and compares its JSON. Passing proves visible-model presentation data changed, with no assertion on a particular preview primitive, pixel output or rich result geometry.

This audit read the retained logs and runner source. It launched no browser, service or compiler.

## What Box and Boolean Union actually draw

Paths in the first two bullets are relative to the CAD artifact's `🏅️standards/🔖️1/🪆️subsets/✳️any` folder.

- **Box.** Under `📚️examples/🖼️assets/🏗️modelDefinitions/📐️spatial.shape/🕹️interactions`, `📦️box.json` declares a `box-preview` with role `preview` in the pointer-driven footprint and height states. `✏️editor/⚙️engine/🕹️interaction/🖼️display/🦀️.rs:294–303` supplies `cornerA`, `cornerB`, `height` and optional `yaw`. The ground plane passes that item through. `🧭️preview-frame/🦀️.rs:9–33,51–56` emits twelve world-space segments for a tilted work plane. The renderer's `World3dHost/🎯️marquee-and-bridges/🟦️.tsx:271–285` draws each segment or the box's translucent Three.js mesh plus edge geometry. `production/preview-commit-run.mjs` can be tightened without changing product code. With the ground plane explicit, require finite `cornerA` and `cornerB`, nonzero footprint, and changed footprint dimensions on the second pointer move, then keep the existing Escape and exact-ID assertions. Do not require nonzero height before the height stage.
- **Boolean Union.** The adjacent `➕️booleanUnion.json:141–230` declares both generic role-`preview` content and a distinct `result` item with role `result`. Under `✏️editor/⚙️engine/🕹️interaction`, `🔮️result/🦀️.rs:116–127,224–262` obtains the shown result from retained edit work, `🧮️edits/🦀️.rs:522–538` extracts and places edges from the result's tessellated BREP, and `🖼️display/🦀️.rs:285–288,521–529,582` emits a separate `{kind:"segment", role:"result", from, to}` per edge. A prior result drawn while a newer one computes carries a warning tone. `✏️editor/🎭️modes/✏️edit/🦀️.rs:645–657` puts the active pane's items on the scene; `World3dHost/🟦️.tsx:302` mirrors the same data in `data-engagement-preview-json`. The existing Box script's role filter cannot observe the Boolean Union result.

The strongest CAD-specific reference is `✏️editor/⚙️engine/🕹️interaction/🧪️tests/🧫️fixtures/🧾️interaction-commits/🔣️.json`, checked by `🧪️tests/🧾️commits/🦀️.rs::every_interaction_commits_the_result_its_fixture_declares`. Its independent Python stdlib oracle `🧪️tests/🌐️languages/🧮️commit-geometry/🐍️.py:54,105–107` derives a union of two side-two cubes at `[0,0,0]` and `[1,1,1]`, expected volume `15` and bounds `[[0,0,0],[3,3,3]]`. The Rust test asserts commit geometry and checks bounds, volume and count where a part preview is captured. The independent third-party `trimesh` and Shapely oracle at `🧰️framework/🔨️modules/🧊️3d/🗿️model/🧪️tests/🩻️integrity/🐍️.py` verifies kernel triangle topology and volume. That oracle does not inspect this CAD interaction or its preview wire.

For one rich browser witness, stage the fixture's two cubes on the default XY plane, select the two exact objects in Boolean Union, and wait **before confirm** for finite **role-`result` segment** endpoints with bounds `[[0,0,0],[3,3,3]]` and seam coverage along `[1,1,2]` to `[1,2,2]`, allowing a split collinear edge and float tolerance. The concave seam is absent from both complete input wireframes and their combined bounding box. Keep the two original document IDs unchanged while observing the result, then confirm and require one replacement. This checks published rich geometry through the actual World3D input lane. It adds no pixel-render or performance claim.

## Stronger Box gate

The existing [Box browser driver](production/preview-commit-run.mjs) now requires exactly one ground-plane item with kind `box-preview` and role `preview`. It checks that both corners are finite, both footprint dimensions are nonzero, and the free corner changes in XY while the picked origin stays fixed within `10⁻⁶`. The shortcut, reference picks, Escape, commit, undo, redo and reload checks still run as before.

The [neutral corner fixture](production/box-preview-footprint.json) starts with the authored commit fixture's origin and footprint and adds a second deterministic free corner. [The test](production/box-preview-footprint.test.mjs) compares the extents to Three.js `Box2`, exercises a role decoy and a primitive decoy, and refuses duplicate Box items, degenerate footprints, nonfinite corners, vertical-only motion, and a moved origin. All 12 assertions passed in `20261226T204500710Z-706-0znw12`. Node parsed the browser driver in `20261226T204500710Z-708-8g7la8`. The updated gate has yet to run on the exact native stage.

```sh
SEMIO_LANGUAGE=en repo capacity run --memory=2200 --cpu=2 -- \
  repo tools exec --light bun -- "$ticket/production/preview-commit-run.mjs" "$origin/"
```

Use the printed loopback origin of the final stage after the static preflight above.
