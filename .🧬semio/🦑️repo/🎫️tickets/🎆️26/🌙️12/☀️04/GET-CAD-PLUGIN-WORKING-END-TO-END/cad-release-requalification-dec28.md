# CAD browser release requalification · December 28

## Source and gate evidence

The public release `9069a1f237f0` returned 404 for the four declared CAD extension descriptors and JavaScript entries. The production CAD site contract now requires a descriptor, bridge, transpiled entry and binary receipt for each declared extension. The static-site contract and packaging regressions passed 4 tests and 121 assertions in `20261228T021925715Z-25207-m0bysa`.

The site assembler now derives executable routes from physically installed extension bridges. It omits uninstalled staging copies, includes extensions that are present only under the installed root, and avoids copying extension builds through the plugin route. The regression failed against the original assembler in `20261228T022623155Z-46075-0reqho`. The current session and staged output gate passed in `20261228T022800773Z-50479-ppi669`, and the independent SQLite route oracle passed in `20261228T022659645Z-47582-a9cii0`.

### Shared renderer dependencies

The worker's peer durability path keeps exact mutation IDs tied to their sealed archive, announces acknowledgements after a successful write, and leaves incomplete coverage pending. The capture fixture failed on the missing source module in `20261228T021440282Z-10718-rxk0ms`. Twelve focused tests with 34 assertions passed in `20261228T021625168Z-16079-ft6p4o`, with an independent SQLite oracle in `20261228T021548645Z-14166-vsxl61`. The CAD and backbone worker source closure passed in `20261228T022028227Z-29560-oqwmul`.

The shell document loader now resolves a spawn owner only when the plugin, app and instance identify exactly one open document. The missing module produced a red test in `20261228T021707589Z-18253-vcxxo8`. The owner fixture and census test passed in `20261228T021730285Z-19220-timyi8`, and the independent SQLite match-cardinality oracle passed in `20261228T022514567Z-42994-dlp1dn`.

## Private browser cut

Current React source produced a packed private browser candidate in `20261228T022731711Z-49301-4ahao9`. The raw browser build used the repository's pinned Node executable with a 2.4 GB V8 heap cap. The test-local Vite loader only adapts source JSON imports missing import attributes. The Node path succeeds where the unminified Bun Vite build was cancelled by the host warden at 4,563 MB in `20261228T022037728Z-30231-59drop`. The private package passed a full file and core check for 1,524 files and 112,764,589 bytes under release `0c664dba22b2`. The carried CAD guest is `f55fec47c591c9fbd797a1618a8b1992c9334073c1d70254196127739f199388`. This cut pairs the current renderer with an older guest to make independent browser checks possible.

The final build requires the current Rust CAD guest, four built and activated extension packages, and the current static-site contract. Browser acceptance requires the interaction catalogue, selection and camera lifecycle, B-rep hierarchy and pick mappings, computation from loaded contributions, real file round trips, accessibility and desktop/mobile interaction. During qualification the Pages checkout remains at the user's current release. See the [build admission audit](cad-build-admission-dec28.md) for verified live compiler requests.

## Subsequent browser evidence

The first diagnostic reached the browser with the wrong catalogue. The CAD entry imports the checked-in generated TypeScript registry directly, and the live registry had withheld the previous guest at channel 27 because the current host publishes channel 28. A private overlay of the two frozen TypeScript registry files restored the historic catalogue for the older guest. The current renderer and carried guest produced `2990e2c7b441` in `20261228T023055589Z-57691-31d0bb`. All 1,524 files and the core digest were verified.

On that cut, real Chromium entered Line from Actions, removed the running tool from Search, locked the length at 3.00 m through the active interaction line, and finished with a trusted viewport click. The model grew from 15 to 16 objects and idle Search returned. The witnessed run was `20261228T023303206Z-62722-2yjh7z`.

Chromium touch emulation at 390 × 844 drew all 15 example objects. The Shape viewport measured 390 × 756 and filled the screen width. A tap opened Actions, another started Line, and the interaction input was fully inside the viewport with at least a 24 × 24 CSS-pixel target. No page errors were seen in `20261228T023700546Z-72829-xqxhjh`.

The exact camera trace `20261228T023613248Z-70095-ej4v5q` found a remaining race. A delayed response to the opening camera fit arrived after the trusted wheel zoom and reverted the actual Three.js camera. The latest wheel acknowledgement then matched the single suppressed echo and did not repair the reverted pose. The camera work now covers ordered in-flight acknowledgements and preserves true external updates.

## Final catalogue preparation

The private catalogue capture reads each built module's actual descriptor through the official registry input view and writes generated TypeScript and JSON to an explicit private root. Running against the current contract with the old guest correctly refused the stale channel in `20261228T023404445Z-64981-nz5a08`. Current browser packaging overlays the two generated sources from the capture root. The same catalogue capture admitted the carried CAD module against its matching channel-27 source in `20261228T023503264Z-67119-g1wihq`. Final mode requires the installed CAD module and each of the four installed extension bridges and checks that every required module is admitted in the `cad` playground. All five Cargo plan invocations resolved the owning workspace and used the locked WASI component build options in `20261228T023749970Z-74966-0jlf2i`.

## Keyboard regression and refreshed renderer

Trusted Chromium keyboard input in `20261228T023910105Z-78094-46gmcx` selected all 15 House objects and left all 15 selected after Escape. The World3d viewport now gives unmodified Escape to its existing clear-selection dispatch when the focused viewport has an idle selection. The mounted fixture covers objects, components, selection domains, empty and passive windows, active and cycling gestures, and modified keys. The SQLite oracle passed all eight rows in `20261228T024258612Z-88944-lzwy53`. The current mounted renderer passed all eight cases in `20261228T024559361Z-97544-06o844`.

The refreshed private renderer `d1ee7e76a077` passed file verification for 1,524 files and 112,756,015 bytes in `20261228T024440442Z-93799-kq41gn`. The exact browser gate `20261228T024637277Z-99254-dm3a6d` passed all five checks including reduced motion, menu focus restoration, tab navigation to the named Shape viewport, Select All and Escape, and keyboard Box cancellation. The moved camera witness `20261228T024527400Z-95963-fvgac5` passed the former wheel snap point, preserved the actual Three.js camera through Box construction and commit, selected all 16 exact IDs, undid to 15 and redid to 16. The exact hover and reload checks remain in progress.

The final packaging runner is `production/pack-candidate.ts`. It captures the current installed descriptors before assembling the renderer or touching the private candidate path. The earlier renderer-only instance correctly failed that preflight because the Building extension was absent in `20261228T024754823Z-3700-fm5nc7`. The qualified build still depends on the current native CAD guest and the four native extension packages.

The follow-up exact Chrome run `20261228T025031816Z-11680-jzxkk6` selected the new Box by its precise ID, restored 16 IDs and the moved camera after reload, and completed another wheel gesture from the restored view with agreeing guest, DOM and Three.js poses. The remaining selection issue in that cut is hover delivery. Real pointer motion at the projected Box hit the correct Shape canvas path at window capture but produced no paint and did not reach later capture/bubble probes. The hover investigation continues independently.

The real Pages checkout was verified clean at its tracked revision in `20261228T025039945Z-12246-qbbdag`. Only the superseded diagnostic outputs were removed in `20261228T025057636Z-13122-stp0a4`. The current renderer candidate and last bootable baseline remain for comparison.

The strict STEP export and reimport passed on `d1ee7e76a077` in `20261228T025155023Z-16050-rlkm87`. Chromium downloaded 110,923 bytes via Export, reimported 15 objects through the file chooser in 7.639 seconds, matched the expected geometry bounds, undid to 15, redid to 30 and reopened all 30 without browser errors.

Live renderer closure later caught a missing PNG/JPEG header dependency in a concurrent shared change. The restored header reads a bounded region and uses existing JPEG parsing. Independent Sharp tests passed 6 of 6 in `20261228T025334354Z-20810-q78768`, and the restored closure reran all eight React Escape cases in `20261228T025423664Z-23167-mopjgq`. See [picture header](cad-picture-header.md).

The strict camera and hover replay passed on `d1ee7e76a077` in `20261228T025518273Z-25869-3lldko`. At the measured Box center, the first trusted motion painted the exact object within 25 ms. A trusted click selected that object. Stationary undo removed the object and retired its hover, redo restored the same ID, and the renderer retained its camera. Reload restored the visible pose and all 16 objects. A physical wheel step afterward moved guest, renderer and Three.js to the same new pose while preserving the target. No extra hover changes were required after testing the idle state independently from a settling gesture.

The updated keyboard numeric witness completed both cases in `20261228T025752022Z-32403-qyme6y` against `d1ee7e76a077`. Line accepted a 37.00 m length after its shortcut, showed the exact locked annotation, and committed geometry on a trusted viewport click. Sphere accepted the diameter shortcut and 2.75, committed geometry, and preserved the original objects. The fixture allows a transient viewport remount during the document transition while checking real instance geometry after it returns.

Five independent Three.js comparisons for Box preview and B-rep projection passed in `20261228T025928871Z-37284-2ogtl4`. Box footprint and height remain tied to the originating corner and match authored size. B-rep tests cover canonical topology, repeated directed uses and tessellation group index mapping. Browser authority for the full B-rep hierarchy still requires the current native guest.

The actual CAD browser entry now resolves the authored extension runtime export through Vite's client resolver in `20261228T030137088Z-43689-lyih06`. This was a link-resolution check and did not activate an extension. Module packages and contribution-driven behavior still require full verification.

The remaining strict format matrix finished successfully on `d1ee7e76a077` in `20261228T025858277Z-35839-qd6c95`. JSON, IFC, glTF, GLB, OBJ, STL, PLY, DWG and DXF each restored 15 objects with matching bounds alongside the original 15, with undo, redo and reload verified. Chromium independently decoded the PNG and SVG exports and found visible geometry in both. The existing IFC and CAD interchange loss notices were observed in the cases where the formats use tessellation or omit metadata. These are renderer diagnostics paired with the previous guest.

The experimental browser candidate with the current CAD extension subscriber packed as `28179412df91` in `20261228T031154657Z-72014-jc91n8`. All 1,524 files and the carried guest core were verified. Its monitored Chromium run `20261228T031233387Z-73754-k4zrc0` opened CAD with the new runtime included and passed the full Actions-to-Line workflow. Because the cut has no native extension packages, it does not prove extension behavior.

The concurrent PNG/JPEG/GIF/BMP header sources were reconciled in favour of signature-based detection and bounded reads. JPEG uses the existing segment walker, the fixed header uses 33 bytes, and later JPEG data stays within the 256 KiB cap. The browser and native raster fitting algorithms clamp the larger fitted side to the pixel budget after rounding. The final header and extent tests passed 15 of 15 in `20261228T031137592Z-71341-0ob3zh`. Sharp and the system BMP codec independently supplied the valid picture dimensions; SQLite reproduced all seven fit results. The native regression uses the same fixed-budget fixture and still awaits compiler admission.

The Artifact hierarchy witness now has a real negative control from the current renderer paired with the previous guest. Chromium created a Box through the public tool in `20261228T031311959Z-75624-fbzbcl`, then stopped at its first required topology check because that visited instance had no canonical B-rep component source. The full hierarchy and exact leaf picks still require the newly compiled guest.

The first fleet attempt for the Building extension reached its worker and started compiler units, then exhausted its 3,600-second limit and 180-second grace while waiting for worker execution. The requester recorded exit 2 and worker-job cancellation in `20261228T021120035Z-1036-00uwm6`. The same standalone extension was restarted through the repository's managed local release lane in `20261228T031452050Z-79801-3fncg3`. The original core build, locally staged remote metadata retry, and the other local extension builds remain separate tracked requests. Fleet progress mislabeling is recorded as `g1-m16-1162`.

The pinned remote core retry at g1-m14 was retired before dispatch once the fleet reported that worker drained for unsaved cache state. The live worker-verified lock route refused the drained worker in `20261228T031613893Z-83780-aw6adl`, and the earlier local metadata attempt exited 130 in `20261228T025335027Z-20904-06exrq`. A fresh unpinned worker-verified lock request uploaded the current core action and entered the fleet scheduler in `20261228T031656998Z-85821-kn1s55`. The current local core request remains separate.

The new local Building lane also encountered disk admission before reaching its compiler. Reclaiming the two own unpacked private diagnostics in `20261228T031636824Z-84956-6cniwj` preserved both packed candidates and their verification hashes. Shared worker caches and live process owners were left under their own resource controls.

## Remaining release gate

- Materialize the native CAD guest and all four extensions into the prepared managed browser instance `.cache/b/p/m/browser/prototype/instances/d28-release/cad`. Check their digest receipts and source freshness, including the Artifact topology, inspector and STEP extension edits. The current CAD browser host requires descriptor channel 28.
- Run the existing activation producer, capture each installed descriptor, and pack the candidate with `production/pack-candidate.ts`. The current static-site contract requires all 16 extension entry files.
- Rerun the strict Artifact hierarchy and identity probe, keyboard and touch, camera and hover, previews, actual extension computation and full file matrix against those exact bytes. Confirm the currently deployed release before running the native Pages install dry-run.
- Install the verified candidate into `/Users/ueli/Documents/cad.semio-tech.com` through the repository's static-site tool. Inspect the resulting checkout and preserve its deployed release. The user owns commit and push.
