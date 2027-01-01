# Editor shell verification

The current pass covers command declaration and ownership, file and archive transfer ownership, undo routing, staged window lifetimes, compact prompt overflow, and shared canvas bounds. The feature reports contain the reproductions and outstanding verification for each path.

- [Command and window action routes](plugin-command-admission-current.md)
- [File and archive transfer ownership](transfer-owner.md)
- [Undo ownership](undo-command-owner-current.md)
- [App Find ownership and focus](app-find-ownership-current.md)
- [Staged actions and window retirement](staged-window-mount-current.md)
- [Shared browser geometry](ui-audit-current.md)
- [Native compute and evaluation status rows](surface-status-row-current.md)
- [Canvas scale and effect bounds](canvas-scale-effect-current.md)
- [World3d viewport textures](WORLD3D-TYPES.md)
- [Lowpoly model and UV native tests](lowpoly-model-camera.md)
- [Generated Wasm typecheck inputs](WASM-TYPECHECK-AUDIT.md)
- [OS TypeScript scan and verified repairs](os-typecheck-triage.md)
- [Surface action ownership](surface-action-owner-implementation.md)
- [NodeGraph operator form Chromium checks](editor-live-audit.md)
- [Gesture ownership and dock selection](gesture-dock-ownership-current.md)
- [Static canvas originals](canvas-original-decoder-current.md)
- [Browser writer and hosted contribution ownership](browser-writer-and-contribution-current.md)
- [Native build admission and selected output](native-build-contracts-current.md)
- [Registry discovery and descriptor admission](registry-discovery-tests-current.md)
- [Fresh component authority](fresh-component-origin-current.md)
- [Local site model and graph ownership](local-site-model-ownership.md)
- [Puzzle and generated async declarations](puzzle-current.md)
- [Terrain locale and mounted controls](terrain-current.md)
- [Host-effects fixture contracts](host-effects-fixtures-current.md)
- [Vite service input ownership](vite-service-input-modes-current.md)
- [Shared Window pane folding and scrolling in Chromium](wide-pane-current.md)
- [Measured Dock rows, scrolling and folding](dock-layout-runtime.md)
- [React modes and the app tool register](mode-tool-register-current.md)
- [React shortcut and command ownership](keyboard-tool-routing-proof.md)
- [Native mode and React artifact requester ownership](mode-and-requester-ownership-current.md)
- [Native keyboard and touch hook ownership](wgpu-hook-owner-routing.md)
- [Native hosted focus-window routing](wgpu-hosted-focus-current.md)
- [Native hosted refresh lifecycle](wgpu-hosted-refresh-current.md)
- [Native hosted paint and retention identity](wgpu-hosted-body-owner-current.md)
- [Unified native hosted window leases](native-hosted-lease-consolidation.md)
- [Native command and action addresses](native-command-window-owner-current.md)
- [Native form page lifetime](native-form-page-lifetime-current.md)
- [Native deferred close lifetime](native-deferred-window-close-current.md)
- [Native window custody identity](window-custody-identity-current.md)
- [Native row-control ownership](row-control-owner-current.md)
- [React row-control scope](row-focus-scope.md)
- [React window focus scope](window-focus-scope.md)
- [React stalled cover scope and recovery](stalled-cover-ownership.md)
- [React window utility retirement](window-utility-retirement.md)
- [Native engagement ownership](engagement-owner-current.md)
- [Native palette and menu window ownership](native-palette-window-activation-current.md)
- [Shared window opening proportions](window-open-layout-shares-current.md)
- [Flow hosted pane acceptance](flow-hosted-pane-acceptance.md)
- [Measured Flow authored layouts](flow-authored-layout-current.md)
- [Native hosted multi-pane implementation map](wgpu-hosted-workspace-map.md)
- [Native hosted dock solver test map](wgpu-hosted-dock-solver-test-map.md)
- [Native active dock interaction map](wgpu-hosted-active-dock-consumers.md)
- [Canvas fit and interrupted-run notices](canvas-fit-and-shell-status-current.md)
- [Shared shell chrome locales](shell-chrome-locales.md)
- [Mounted file cancellation and locale checks](file-answer-locales.md)
- [Product settings visibility](settings-product-visibility-current.md)
- [World3d rig skin fallback and accessible notices](rig-skin-fallback-current.md)
- [Portable catalog custody and document-set cancellation](document-import-custody-current.md)
- [Verified portable catalog staging](catalog-import-current-contract.md)
- [Media and saved preview ownership](media-and-saved-picture-current.md)
- [Exact archive operation identities](archive-operation-precision-current.md)
- [Retained source publication custody](site-retained-source-current.md)
- [Font build fixture audit](native-font-diagnostic-audit.md)
- [Prebuilt browser editor availability](browser-editor-prebuilt.md)
- [Last picture document ownership](last-picture-document-owner-current.md)
- [Retired folder capture copies](folder-capture-protocol-audit.md)
- [Restored files from staged deletions](native-preview-stale-copies.md)
- [Exact archive transfer owner](archive-transfer-owner.md)
- [Site receipt activation and native TypeScript syntax](site-receipt-and-erasable-current.md)
- [Flow playground source selection](playground-source-stage-current.md)
- [Playground preflight findings](repo-preflight-current.md)
- [Build, scheduler, and resident capacity contracts](repo-build-contracts-current.md)

## Latest checks

- The combined browser scope passed 339 tests across 23 suites. It includes the command funnel, app file routing, staged dialogs, keyboard scopes, Find in moved docks and nested shells, Window pane controls, canvas display scale, and World3d texture retirement. Nine additional Dock tests and 34 contribution and fault tests passed.
- The registry and Wasm optimizer run passed 33 tests. The fresh-component origin suite passed all three tests. The local-site graph integration passed all nine clean and changed-source cases and verified that no lease state was written into the frozen checkout.
- Repository TypeScript semantic checks passed for the selected changed browser sources. A full pass with the native TypeScript preview completed and exposed broader errors across the OS and its dependencies. The complete canonical OS typecheck remains open.
- The normal React config passed 16 tests covering the canvas original port, dock selection, and release ordering. The normal WGPU browser config passed the three static original decoder tests. The terrain suite passed 90 checks across 26 files.
- The React runtime admission suite passed all 17 tests. The host-effects suite passed 47 tests. Chromium checked folding and scrolling in shared Window panes with long German labels across five geometries.
- The normal WGPU browser config passed 50 focused cases for command shortcuts, window action targeting, and World3d surface verbs.
- The portable pointer-lane fixture passed all six checks against Three.js. Its TypeScript root passed. The full native interaction suite remains open.
- Bun passed the history acceptance test, the 14 canvas and compositor tests, and all 43 document recovery library and contract tests.
- Chromium checked the compact and wide prompt at 320, 528, 640, and 1024 px and the dynamic utility reserve at 320 and 1024 px.
- Lowpoly passed seven model and eight UV native tests. Puzzle 2D's monolithic test compiled but exceeded the native linker memory limit. A narrower fixture target exists.
- Three WGPU integration attempts and one metadata-only check ended with SIGTERM before reaching the shell tests. The Puzzle retry also stopped under host memory pressure. Fleet retries found insufficient capacity and then a hub hold on test operations. Extracted Rust and SQLite checked command routing, mounted window scope, file transfers, Find ownership, canvas effects, and surface status row geometry independently. Fleet blocker `g1-m21-782` tracks native validation.
- One native fleet submission found at most 5,420 MB available on an eligible worker, below the 5,500 MB reservation. The latest submission reached a drained worker and the hub held remote test operations. A new native-preview TypeScript snapshot reported 1,162 diagnostics across the OS and its dependencies while the shared tree was changing. Focused checks after that snapshot are listed in the individual reports.
- The artifact requester and receipt suites passed eight tests, and the mounted browser transfer and form suites passed 21. Extracted Rust and SQLite agreed on seven native mode focus cases and four explicit mode addresses. Partial graph memo retention and competing publication passed in the 28-test graph memo run.
- The repeat browser ownership run passed all 339 tests. The mounted Layout story showed one shared compositor segment at every sampled point on five desktop and mobile seams. The native shortcut and hook integration tests are authored and syntax-checked, with runtime execution still open.
- The canonical React host-effects suite passed 59 tests, including the signed Puzzle catalog and both local document-set terminal outcomes. ChromePanels passed 25 tests and the mounted rig suite passed 17.
- After removal of the restored copies and the archive transfer fix, 339 browser ownership tests and 34 canonical React document-library tests passed. A concurrent native TypeScript snapshot reported 1,047 diagnostics across the OS and its dependencies. The archive transfer and latest-save retry suites passed 39 tests.
- Native command and action selectors agreed with SQLite on 18 cases. The native page lifetime trace agreed on seven transitions. Both exercises compiled extracted production methods. Full native shell execution and a live Flow editor session remain open.
- The hosted paint and retention paths passed seven extracted Rust cases against SQLite. The standalone hosted focus, refresh and palette owner checks passed. The React window and row scope suites passed 53 checks combined, and the mounted stalled cover passed its two actor and recovery checks.
- The canonical React focus-window suite passed all 32 cases, and six native opening proportions matched SQLite. Chromium and the engine surface suite passed all 12 cases. Native palette and menu addresses matched SQLite in eight cases. The React utility retirement suite passed 22 ledger checks and a mounted sibling gesture check. The site publisher passed 47 tests, including the Flow publication case.
- A later native TypeScript snapshot reported 1,016 diagnostics across the active OS tree and its dependencies. Focused sources for the renderer repairs passed independently. The native lease consolidation passed seven body-owner, seven refresh, and seven witness-owner cases with source-extracted Rust. Native engagement routing passed six cases. The browser site publisher, candidate, and 47-test site fixture all passed their focused TypeScript checks.

The monorepo-wide goal and ticket remain active. Verification outside the listed projects and target platforms remains open.

- [Browser agent program ownership](browser-agent-program-owner-current.md)

- [Browser command form reveal](browser-command-form-current.md)

- [Browser focus and mode admission](browser-focus-mode-admission-current.md)
- [Archive transfer custody](archive-transfer-custody-current.md)

- [Native hosted page routing](native-hosted-form-pages-current.md)
- [Remodel control seams](remodel-control-gaps.md)
- [Acoustic listening seams](acoustic-listening-border.md)
- [Paged folder ingress reachability](folder-ingress-reachability-current.md)

- [Native dock captions and layout retirement](dock-chrome-pane-lifetime-current.md)
- [Native hosted named modes](native-hosted-topology-mode.md)
- [Document editor gap audit](document-editor-gap-audit.md)
- [XLSX and PPTX overflow audit](xlsx-pptx-overflow-audit.md)

- [Native dock rebuild witness scope](native-dock-witness-owners-current.md)
- [Addressed shortcut catalogue](addressed-shortcut-catalogue-current.md)

- [Native agent mounted route census](native-agent-mounted-routes-current.md)
- [Nested-shell keyboard retirement](nested-shell-keyboard-retirement-current.md)

- [Native pane viewport ownership](native-painted-pane-viewport-current.md)

- [Mode refresh and compact controls](browser-mode-refresh-and-controls-current.md)

- [OS fixture and offline distribution contracts](os-fixture-and-offline-contracts-current.md)

- [World selection and viewport keyboard ownership](world-selection-viewport-keyboard-current.md)

- [React pane-local tree viewports](react-tree-pane-viewports-current.md)

- [Native concrete input and pane routing](native-concrete-pane-routing.md)

- [Browser program ownership corpus](program-owner-migration.md)

- [Forms response status panes](forms-response-pane-current.md)

- [Sourcing filter row](sourcing-filter-wrap.md)

- [DWG shared sheet strip](dwg-sheet-strip-wrap.md)

- [Initial utility and action rail gating](initial-utility-action-gating.md)

- [Native World3D camera keyboard routing](native-world-viewport-keyboard.md)

- [Browser startup and opening cancellation](browser-startup-cancellation-current.md)

- [Startup cancellation mounted fixture](startup-cancel-regression.md)

- [Search command and window action ownership](search-command-action-ownership.md)
- [Browser opening leases and cancellation](browser-opening-lease-and-cancellation.md)
- [Guarded startup window configuration restore](startup-config-restore-cancellation.md)
- [Normal document opening cancellation review](normal-open-cancellation-review.md)
- [Native sibling utility and action routing](native-sibling-utility-routing.md)
- [Native world nudge delivery review](native-world-nudge-review.md)
- [Note footer engagement and locale](note-engagement.md)
- [Tree inline action test](tree-inline-actions-test.md)
- [Normal document opening signal guards](normal-open-signal-guards.md)
- [Renderer pane, diagnostic material and contribution suites](renderer-pane-and-contribution-tests-current.md)
- [Thumbnail and saved-picture current verification](saved-thumbnail-current-review.md)
- [Canvas2D neutral fixture type checks](canvas-fixture-types-current.md)
- [Native deferred blur ownership](native-window-blur-ownership.md)
- [Native command focus ownership](native-app-command-focus.md)
- [Editable controls and maximize fixtures](editable-maximize-fixture-current.md)
- [FEM transport seams and wrapping](fem-transport-wrap.md)
- [UI dialog story ownership and staged controls](uidialog-story-boundary.md)
- [Browser worker frame and mounted refresh coverage](renderer-frame-and-refresh-current.md)
- [First-drawing startup and renderer suite enrollment](first-drawing-startup-and-runner-current.md)
- [FEM Draw Solid controls](fem-draw-solid-wrap.md)
- [TIFF page selector](tiff-page-selector-wrap.md)
- [Browser windowless command ownership](windowless-command-owner.md)
- [Browser command and tool integration current verification](command-tool-integration-current.md)
- [Native NodeGraph Find row ownership](native-find-row-ownership.md)
- [Native authored scroll axes](native-authored-scroll-axes.md)
- [Native shell wheel routing audit](native-shell-wheel-routing-audit.md)
- [Authored narrow-pane editor changes](authored-ui-index.md)
- [Authored fixture activation](authored-fixture-activation.md)
- [Renderer test registry](renderer-runner-registry-current.md)
- [WGPU runtime admission and diagnostics](wgpu-runtime-admission-and-diagnostics.md)
- [WGPU browser package ownership](wgpu-browser-package-authority-current.md)
- [Native textarea scroll ownership](native-textarea-wheel-routing.md)
- [Exact pane close ownership](shell-pane-close-ownership-current.md)
- [Mobile sheet focus ownership](mobile-sheet-focus-ownership-current.md)
- [Compact Chromium check](compact-current-chromium-audit.md)
- [Separate native frame dispatcher audit](native-frame-dispatch-scroll-audit.md)
- [Canvas navigation and row actions](canvas-navigation-and-row-action-current.md)
- [Renderer dependency ownership](renderer-dependency-ownership-current.md)
- [React renderer baseline and seams](react-renderer-baseline-and-seams.md)
- [NodeGraph edit rows](node-graph-rows-current.md)
- [Accessible NodeGraph outline](node-graph-outline-ownership.md)
- [World3D framing and React fixtures](react-framing-and-fixture-verification-current.md)
- [Native stepper held actions](native-stepper-held-actions-current.md)
- [Current shared-tree validation blockers](shared-tree-validation-blockers-current.md)
- [React chrome language and settings](react-chrome-language-settings.md)
- [React custody suite enrollment](react-custody-suite-enrollment.md)
- [WGPU standalone suite enrollment](wgpu-standalone-suite-enrollment.md)
- [History draft and mutation checks](history-draft-mutation-current.md)
- [Icon export, presentation and lighting](icon-export-presentation-lighting-current.md)
- [WGPU embedded dev boot](embedded-wgpu-dev-boot-current.md)
- [WGPU folder, extension and document ownership](wgpu-browser-door-and-owner-regressions.md)
- [WGPU tutorial and driver test wiring](wgpu-tutorial-driver-test-wiring.md)
- [WGPU hub and shell ownership test wiring](wgpu-hub-component-test-wiring.md)
- [WGPU worker routes and browser seams](wgpu-seam-routes-worker-current.md)
- [Native scroll patch review](native-scroll-patch-peer-review.md)
- [Authored panel scroll audit](authored-panel-scroll-audit.md)
- [Fleet inbox audit](fleet-agent-inbox-audit.md)

The browser renderer reruns passed 324 tests across 11 suites for document opening, window configuration, refresh, menus and pending previews, and 204 tests across seven suites for editable controls, window actions, pane folds, modes and tools. The two command suites that had stopped during collection passed all 95 tests after their concurrent model dependencies appeared.

- [Shell registry and input ownership](renderer-registry-and-shell-ownership-current.md)
- [Complete WGPU browser run](wgpu-browser-final-verification-current.md)
- [Shared UI batched verification](ui-batched-current.md)
- [Navbar rail and compact geometry](navbar-rail-compact-current.md)
- [Paint2D enrollment](react-paint-suite-enrollment.md)
- [Raster and palette fixtures](react-raster-palette-fixtures.md)
- [History and opening progress](history-opening-enrollment-current.md)
- [Canvas gallery and orbit custody](canvas-gallery-store-rerun.md)
- [Photo pipeline tests](photo-pipeline-enrollment.md)
- [World3D adapter and matrix tests](world3d-adapter-matrix-enrollment.md)
- [DOCX formatting wrap](docx-formatting-wrap.md)

- [Suite guard exceptions](suite-guard-exceptions-audit.md)
- [DXF geometry and independent audit](dxf-export-geometry.md)
- [World3D mounted scene tests](world-host-scene-test-seams.md)
- [Fresh history and guest runtime](fresh-history-runtime-enrollment-current.md)
- [Additional renderer ownership enrollment](renderer-four-enrollment-current.md)
- [Surface preview ownership](surface-preview-ownership-enrollment.md)
- [Notice and activation scope](notice-activation-enrollment.md)
- [Interpreter row captions and surface review](react-caption-review-palette.md)

- [World3D focus and pointer ownership](world3d-input-ownership-current.md)

- [Window ownership, model import and gumball parity](scope-model-and-gumball-current.md)

- [Renderer verification after complete suite enrollment](renderer-verification-after-enrollment.md)
- [Compact tables and window rails](compact-table-and-window-rails.md)
- [Hosted native window focus](hosted-window-focus-current.md)
- [Native interaction selection ownership](native-interaction-selection-ownership-current.md)

- [React dialog and selection ownership](react-dialog-and-selection-owners-current.md)
- [Native dialog ownership](native-dialog-owners-current.md)
- [Editor and document library regression reconciliation](editor-live-regression-reconciliation.md)
- [Clipboard and window control ownership](clipboard-and-window-controls-current.md)
- [Renderer surface and module reconciliation](renderer-surface-and-module-reconciliation.md)
- [Shared UI and native target reconciliation](native-target-and-shared-ui-reconciliation.md)
- [Board outline and latest ownership checks](shared-outline-and-late-worktree.md)
