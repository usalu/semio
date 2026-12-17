# Continuous Brush Browser Check (2026-12-13)

Normal React on http://localhost:6167, fresh browser context, one headed Chromium, no response package overrides. Run using `RASTER_BROWSER_HEADED=1 RASTER_CHECK_CONTINUOUS_BRUSH=1 RASTER_WORKFLOW_IMPORT_SIZE=128 repo tools exec --light bun -- <ticket>/🔬️raster-browser-workflow.ts http://localhost:6167`. The test imports a solid 128×128 fixture, independently decodes it with sharp, verifies every exported original pixel, then performs 60 pointer moves across three legs. It observes overlay alpha and the asset key while the button is held, and requests exact path pixels, an untouched control, Undo and Redo after commit.

Two runs failed at the first path pixel: `20261213T052222093Z-58513-sjrba0` and `20261213T052344171Z-59621-qtzmlf`. The latter measured 5,399 nontransparent overlay pixels after 1,003 ms of drag, with the original authoritative asset key still present before release. A different image key appeared 3,478 ms after release; Edit applied appeared after 12,302 ms. After another three seconds the key changed again, and the exported PNG had the exact original SHA-256 `8011559099e748dd9e00aff212121b195765c1c89f82620a7bf2c9cd6ccde76e`. The first changed key was `image-6596740c022d0220`; the final key was `image-4a5ebd3cfbc889a9`. This demonstrates that preview and publication occur but the completed output did not retain the painted path in these runs. Undo/Redo and the control pixel assertions were not reached. The measurements do not establish which operation overwrote the result.

The browser exited and closed after each run. No product files were changed and no Rust builds were started.


## Payload And Comparison

The two-point first-leg control `20261213T052555536Z-61143-43rp9m` passed: exact changed pixels at three path samples, unchanged distant control, and byte-exact exported Undo/Redo. It used the same selected layer, viewport and fixture. The typed payload was `(25.117, 31.023)` to `(99.930, 31.023)` with duplicate endpoint; color `#2878dc`, size 24, opacity 1, source `(23,120,80,255)`, pixels target. Overlay appeared within 33 ms; changed asset after 916 ms, Edit applied after 936 ms.

Instrumented long run `20261213T052730126Z-62405-ern0ss` dispatched three 16-point stream commands, then a 14-point commit tail with the same gesture and layer. The stream segments ran from `(25.117,31.023)` to `(81.227,31.023)`, `(84.967,31.023)` to `(99.930,66.215)`, and `(99.930,69.414)` to `(75.813,95.008)`; commit ran `(72.367,95.008)` to `(31.023,95.008)`. Color, opacity, target and dimensions matched the control. First changed key appeared at 3,903 ms, Edit applied at 12,761 ms, final displayed key `image-4a5ebd3cfbc889a9` differed from the first changed key.

Live editing-overlay asset capture in `20261213T052907720Z-63546-euf1c3` independently decoded that final 128×128 PNG and found 10,752 changed RGBA channels, while the exported composite exactly matched the original. The displayed asset can be a retained open-stroke preview; this observation does not establish that the export operation itself is faulty.

## Receipt Serialization Diagnostic

`20261213T053041282Z-64736-ogzjbj` added a ticket-only response probe that queued each stream and commit behind the preceding normal dispatch Promise. The three stream operations began/finished at 39093/43177, 43177/47565, and 47565/51525 ms; each receipt reported applied. Commit began/finished at 51525/52499 ms. The result still failed at the first exported path sample: the final displayed 128×128 asset had blue `(40,120,220,255)` at all seven path samples and original `(23,120,80,255)` at control `(10,115)`, but the exported 512×512 PNG was byte-identical to the original. Serializing normal dispatch receipts alone therefore did not resolve the observed discrepancy. Undo/Redo for the continuous stroke remained unverified.


## History And Archive Diagnostic

Run `20261213T053253976Z-66279-ybdcv0` used the ordinary unsequenced drag and continued after measuring the unchanged export. The first Undo removed the Imported Image layer and the export became fully transparent. Redo restored the imported layer and original export. The still-live surface displayed the painted preview key after Redo, despite the unchanged canonical export. Exporting the archive after Redo and reopening it in a fresh context restored the original import key and exact original PNG; all seven stroke path samples remained source green. This supports that no canonical stroke edit was available to Undo or persisted in that archive. The command History tab exposed Undo and Redo but no author or revision rows; the separate history drawer was not inspected. The browser closed successfully.


## Once-Route And Live Bounded Draft

Private response-only suppression of streaming, run `20261213T053613977Z-68815-cwif5d`, sent one 62-point stroke with no phase, and passed seven independently decoded path points, the distant control, exact Undo/Redo and archive reopen. The preview contained 5,399 pixels; publication and Edit applied followed release at 830 and 845 ms.

The production bounded-draft source was then live in normal React :6167. Run `20261213T054152758Z-72788-6vsw1a` used observational instrumentation only and passed the same path, control, full pixel Undo/Redo and archive reopen. It sent one 62-point phase-absent stroke; preview 5,399 pixels at 1,010 ms of drag, first published key at 827 ms after release and Edit applied at 842 ms. Reopened PNG SHA-256 `562e5e817edad2aab4c63c0c200dad93201b1bcdf89f61acabd3ec08e9830b5f` matched the post-edit export. This does not cover the >2048-point rollover path.

## Host Event Probe And Reinstated Streaming

The pre-change :6172 run `20261213T053837880Z-70421-3b4par` observed pointerup at 47807.9 ms, commit dispatch at 47811 ms, and lostcapture at 47813.1 ms with `wasReleased=true`; no captureLost was forwarded. Commit completion preceded the later focus blur, so host capture-loss cancellation was not observed.

Run `20261213T054359725Z-74491-f7awry` privately reinstated the prior 16-sample batching in the served response and reproduced unchanged export after three stream commands and a commit tail. Pointerup was marked released, and blur arrived only after commit receipt. Guest output included an intermediate paintStroke operation reporting a refused job followed by a later accepted session; this alone does not establish cause. Its compacted console output is held in the local repo run log. No product file was altered by either diagnostic.


## Typed Publication Lanes

Private :6172 run `20261213T054910671Z-77958-6weiq5` reinstated 16-sample batching and observed the parsed typed-operation pages in the React router. Stream operations 1600–1602 and the explicitly phase-commit operation 1603 each emitted lane 13 (42 bytes), lane 8 (15 bytes), and lane 10 terminal (24 bytes), sequences 0–2, receiver 1 and generation 5. No lane 0 artifact or lane 11 fault was observed for the commit. The commit was dispatched at 46101.7 ms and its pages arrived at 59447.4, 59461.0 and 59464.1 ms. The exported PNG remained the original. A later operation 1664 emitted the same lanes after the subsequent focus blur. These pages show transient publication for the commit but do not alone explain why it was chosen.


## Shell Invocation To Publication Mapping

Private :6172 run `20261213T055429172Z-82568-8tr1g4` observed the actual serialized `handleCommand` JSON as well as the shell started-operation receipt. Three 16-point `stream` commands started operations 1600–1602, and the 14-point `commit` command started operation 1603, all generation 5 and the same layer and gesture. The serialized commit retained `phase: commit` and the gesture. Its command address used plugin `raster`, app `s.raster.raster@1/*#editor`, command `paintStroke`. Typed result pages for 1603 were lanes 13, 8 and 10 only, with no lane 0 artifact or lane 11 fault; the exported image remained unchanged. The browser closed.


## Candidate 6173 Acceptance

The continuation Cargo receipt and nine source input digests matched the build provenance. The served factory and all three core SHA-256 values matched the prepared candidate; core SHA-256 `a3142619a2563488e0b0d3ef26294365fc7d8eaab63249a3ee09f170ed1dcda0`. The clean :6173 service remains available.

A true 2,909-move default-size drag crossed the 2,048-sample rollover in `20261213T072203511Z-63485-wubk57`. The stream receipt reported `completion-unconfirmed` after 30 seconds; later the same-strokeId 863-point commit operation emitted artifact lane 0. Seven independently decoded path points and an untouched control passed. Full original/edited PNG Undo and Redo and fresh archive reopen matched exactly. The probe exited 0 after its pixel/history/archive checks, but does not assert stream receipt success, so this is not a clean operation acceptance. An earlier run `20261213T071002043Z-47702-6nmnlx` showed the same refusal and artifact but its ticket logging failed on BigInt before history; it is superseded for those checks.

A size-3 fallback `20261213T071236712Z-50636-h8jygx` passed the same >2,048 movement, exact path/control, full Undo/Redo and archive reopen, with an applied stream receipt and same-strokeId commit artifact lane 0. The regular 60-move default-size one-shot `20261213T071531796Z-54972-g92ipb` passed exact path/control, Undo/Redo and archive reopen; release to asset publication 871 ms, Edit applied 883 ms.

Stock Bucket/Wand `20261213T071730966Z-60111-y9kh2j` passed; Wand visible selection boundary appeared in 21,810 ms. Flatten/history `20261213T071820781Z-60843-wyc3fb` passed pixel-exact flatten, Undo and editable archive reopen; bake published in 82,011 ms versus the prior 83,022 ms. These are single runs with uncontrolled load and do not establish a performance improvement.
