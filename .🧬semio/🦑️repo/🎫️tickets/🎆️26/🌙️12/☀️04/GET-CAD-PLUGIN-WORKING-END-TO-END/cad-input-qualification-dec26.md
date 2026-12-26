# CAD input handoff and gesture ordering

The browser release still demonstrates a successful inline `d 2.75` followed by Enter and a failure with separate physical `d` and numeric input. The source and test changes here address independently reproducible input ordering and routing defects. A compiled Pages run remains necessary to determine the physical failure’s cause and verify the resulting authoring workflow.

## Gesture ordering

The shell formerly sent the selection of an active transition directly while using the gesture barrier for typing, submission and Escape. Both a physical transition shortcut and a click on the Diameter value send `engagementPossibleSelect`. They now wait for pending viewport gestures. Idle selections continue to dispatch immediately. The applicable renderer cases failed before the change and all seven passed afterwards. See [Window engagement ordering](window-engagement-order.md).

The barrier formerly released any lane that arrived early while another lane was still sending pre-key input. A later pointer release could therefore appear before the shortcut. Both lanes now wait until the shortcut finishes, and the CAD World3D press and release queue registers with that same barrier for its mounted lifetime. The queue retains its existing send behavior, and unmounting removes the registration.

- A two-lane test observed a post-key release arriving before the key in `20261226T163532562Z-58521-iwcxfa`. All 58 cases passed after both lanes held through key completion in `20261226T163605738Z-59554-uadb3z`.
- The same language-neutral sequence was independently reproduced with RxJS `forkJoin` and `concatMap` in `20261226T163605740Z-59555-y8ikmf`.
- The viewport’s actual sequential queue lacked the barrier contract before the change (`20261226T163810582Z-63957-7r7vjo`). All 59 ledger cases passed with that contract in `20261226T163858326Z-65489-zf8kf3`.
- The final combined run passed all 78 ledger and mounted World3D pointer cases in `20261226T164112796Z-70300-kx9e51`. The mounted cases now check that an engagement shortcut waits for the actual pending viewport release. All 15 Canvas2D gesture cases passed separately in `20261226T164821015Z-10164-5v8hj3`. With the shell search command integration included, the final renderer run passed all 100 tests across four suites in `20261226T165021603Z-22010-fiw3s8`.

## Submit the visible line

The shell transmits the exact string from the command field. CAD previously discarded that string in the submit command mapper and processed the window’s last persisted draft. The DSL command and mapper now preserve an optional submitted value. The handler uses a supplied string, including an explicit empty string, while a programmatic confirm with no argument uses the transient draft. The new fixture covers a stale `n` draft and a submitted `d 2.75`, with expected radius 1.375 and diameter extent 2.75 on all three axes. The independent Python fixture oracle passed and the owning Rust test target was resolved by dry run. The Three.js bounding-box oracle independently returned the same radius and three extents in `20261226T164846139Z-12649-lgo2eo`. The native integration test remains unrun. See [CAD browser and source audit](workflow-coverage-audit.md).

## Release state

The Pages checkout still selects `3c5f0a81d422`. The current queued Vite run uses the frozen guest and qualifies the earlier Window changes. A renderer build from the expanded current source and a compiled CAD guest remain necessary. The active capacity blocker and prior release evidence are in [Pages qualification](cad-pages-native-qualification-dec26.md).

## Build admission

The active Vite run passed its initial memory grant and reached the 13.5 GiB hard disk watermark. The repository cleaner reported zero eligible removals. An unopened 1,917,972,480-byte obsolete native diagnostic executable and the remaining verified idle build subtree from the same superseded partition were removed. The two measured recoveries were 1,918,357,504 and 11,326,058,496 bytes (`20261226T164501343Z-91042-lm7zrv`, `20261226T164710377Z-3368-o3zjii`). The separate b191 native test partition, current `w-v192r`/`i/v192r` warm browser inputs, and Pages checkout were preserved. The disk guard released the original run. Its 1,500 MB compilation request and the 2,200 MB materials browser request remain in the host memory queue. The audit identifies the retired diagnostic path and the verification before removal. See [disk recovery audit](cad-disk-recovery-dec26.md).

## Full release source and admission

The repository recorded the witnessed 207,948-file source digest sha256:d1cd517a267c7c444b7e795278f57086ddbf57cc23382a772e8627d4b8488a76 in 20261226T165942712Z-51612-s83l4q. Five release-critical files independently matched the live bytes and the captured execution manifest, including both shell ordering files, the Rust command and mapper, and the Rust regression (20261226T170513555Z-66527-i1690q). The describe command captured the graph source and cannot share its task-scoped retained pin with the build target.

The full release target was submitted as 20261226T170540441Z-68004-t4wfgz. It confirmed that graph and execution will read the same immutable snapshot with one declared output published back. Its initial 2,304 MB request is waiting for host admission. The earlier Window-only Vite job and browser checks remain separate. The Pages entry still selects 3c5f0a81d422, matches the earlier verified root entry byte for byte, and retains b62e9e71c9b6 (20261226T170612461Z-70138-l9lk7m).

The full release gained a 3,553 MB grant and captured 207,955 entries as sha256:57a0119eb43b5760e77bff0c45f79839728dcd4767e746b034c12fe898c25a63 in managed lane repo-3. It stopped before compilation: the graph directory measured 6,947 MiB against a 6,144 MiB quota (reference 98f0a127). The same refusal stopped the earlier describe task (2caa692f). The graph collector reclaimed 0 B and reported six selections referenced (20261226T171341638Z-97560-uqcat2). Repo blocker g1-m16-945 tracks the over-quota recovery path. Native fallback preflight uses the exact managed repo-3 capture.

The Window-only Vite job exited 0 in 20261226T161347122Z-2263-1l80qs. The temporary portable pack and strict pointer witness follow separately. The focused native preview test resolved to the CAD play library in 20261226T171057896Z-86716-xq9y9a and Cargo began compiling it in 20261226T171150579Z-88195-che6ri. See [preview BREP roster](cad-preview-brep-roster.md).

The managed source capture was independently checked against all eight updated typed-submit and pane-roster source/fixture files (20261226T172010781Z-22995-ht08hd). The exact native guest link is queued under a 4,100 MB grant as 20261226T171743172Z-9013-ev5xyw. A separate repository lane lease protects repo-3 and records its full metadata fingerprints through link completion (20261226T171909206Z-17089-afiql2). See [exact fallback link preflight](cad-exact-fallback-link-preflight.md). The earlier Window-only disposable pack is waiting for 2,300 MB as 20261226T171122406Z-88728-tbmzbs.

Chrome confirmed Steel assignment and three-click creation of the P1 construction plane on the selected packaged release. Remaining plane assertions and layer edits stopped at harness clicks, and targeted row tests are staged for another browser run. See [material and construction-plane evidence](cad-materials-planes-browser-dec26.md). The desktop and phone touch smoke case is ready and syntax checked. See [responsive browser acceptance](cad-responsive-browser-dec26.md).
