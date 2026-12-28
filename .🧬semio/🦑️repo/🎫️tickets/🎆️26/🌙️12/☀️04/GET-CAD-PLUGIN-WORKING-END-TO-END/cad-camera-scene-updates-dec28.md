# CAD camera and viewport scene updates

The installed Pages checkout and the retained stage `/Users/ueli/.sbc/rc13-qual` both advertise release `9069a1f237f0`. Their index SHA-256 is `c5737aec342f1a1949dce6f8a2f3c9ea9ddbf37129a5dba288a2e4bacc4d14bb`. Their static-site manifest SHA-256 is `5e9778fdef5948e5fd2ef7cbf6aca36c1d3dcf2292eaadfa1bf0ce6b7bbd72e2`. The stage is read-only for this task.

CAD's normal fit revision is keyed to document and pane. An ordinary edit does not issue another fit revision. The renderer kept the live pose at window scope, while the applied-fit key and partial-fit clock lived under the mounted canvas. A canvas remount could therefore reacquire a completed fit against the edited content and move its target. Fit memory now belongs to the existing per-window viewport snapshot. A genuinely new fit key still frames the changed extent and begins its own wait for late meshes.

The document opening arming code also sent a startup `setCamera` on any viewport mount, using the guest seed when the remounted viewport already had a local pose. Ordinary mounting now stays passive. Mount while the opening gate is active, explicit camera requests, and switch completion still use the existing report route. The report carries the current viewport pose and records it as a local echo, so its reply cannot reseed the same camera.

- Mounted fit regression `20261228T020416818Z-80233-yosi9h` passed. Three.js measured initial and widened world boxes. The view retained its initial fitted target when the same window remounted on edited geometry, then framed the widened scene on a new fit revision.
- `20261228T020335984Z-78033-urroe9` passed nine scoped fit-arrival and first-visit checks, including independent Three.js projection and bounds checks. Its initial mounted attempt needed current R3F mock events and a batched geometry path, then passed as recorded above.
- Before the opening report fix, `20261228T020738738Z-90286-3fah51` showed unsolicited reports in both declared-capability cases and a stale camera during document opening. After the fix, `20261228T020815355Z-91946-6gcldl` passed all three mounted checks. Physical camera sync sent one action when declared and zero when undeclared. Active opening mount and explicit request each sent one tick containing the independently calculated retained position.
- Combined camera framing, fit-arrival and mounted camera-sync checks passed 23 tests in three files in `20261228T021018116Z-97723-03vb4i`.
- A focused Chrome probe in [cad-camera-scene-updates-dec28.mjs](cad-camera-scene-updates-dec28.mjs) records guest and viewport poses across focus, an actual new Box, exact-ID viewport selection, undo, redo, and reload after navigation. Syntax validation passed in `20261228T020848463Z-94064-4ik6ab`. The managed baseline request `20261228T015713460Z-59088-c4k8jv` was cancelled before launch after waiting for capacity. Native fallback admitted the RC13 initial run `20261228T020959826Z-96781-xaas6a`. Its trusted Box pick, exact selection, all-object selection, undo, and redo all kept the viewport pose. The script reported one false camera change because the first click represented the equivalent perspective up vector explicitly as [0,0,1] instead of omitting it. The comparison now uses that perspective default. The moved-camera baseline passed, and revised renderer qualification is pending.

With one reserved Chrome session, run the attached witness for `initial` and `moved` against the wanted stage and its exact release.

```sh
SEMIO_LANGUAGE=en repo capacity run --memory=2200 --cpu=2 -- repo tools exec --light bun -- "./$ticket/cad-camera-scene-updates-dec28.mjs" "$stage" "$release" initial
SEMIO_LANGUAGE=en repo capacity run --memory=2200 --cpu=2 -- repo tools exec --light bun -- "./$ticket/cad-camera-scene-updates-dec28.mjs" "$stage" "$release" moved
```

## Trusted viewport and history evidence

Chrome run `20261228T021046636Z-98960-g1tzxc` passed against exact RC13. The wheel moved the camera to [11.0798,-6.6798,6.7615] with target [3,1.4,1.375], and the guest published the same pose. Trusted viewport hit at x125/y309 selected exactly the new Box by its live ID. The camera pose and exact IDs persisted through selection, undo, redo, and reload.

Both runs revealed a stale hover after undo. Removed Box ID disappeared from scene instances and guest selection but remained the painted hover while the pointer was stationary. This matters because the renderer’s underlying raycast claim can also be used for member picking. The instance layer now filters the published hover against resident instances and aliases. When the exact locally pointed instance disappears, it withdraws that claim through the host’s existing hover-release route, clears component hover for the same object, and sends the matching guest clear. The browser witness now asserts that undo removes that exact hover without pointer motion.

The mounted regression used Three.js ray intersections as the independent oracle and verified the visible hover and guest clear across the removal. Combined camera framing, fit arrivals, camera dispatch and hover gate `20261228T021541924Z-13777-acn10m` passed 27 tests across three files. The legacy coincident-line component test was also tried in `20261228T021511835Z-12272-udb7be`; the DOM-only fixture lacked Three.js group userData and faulted during attachment before its hover assertion.

Viewport hover retirement also preserves cross-window ownership. When the same update establishes another viewport as the hover source, the old local raycast claim expires without publishing a clear over the other viewport’s valid hover. Both removal and handoff mounted regressions passed in the final 28-test, three-file run `20261228T021720676Z-18668-rd7h8p`. The current browser witness syntax check is `20261228T021620469Z-15859-ov89w5`. The final production-file digest inventory is `20261228T021729931Z-19202-mlyv7i`.
