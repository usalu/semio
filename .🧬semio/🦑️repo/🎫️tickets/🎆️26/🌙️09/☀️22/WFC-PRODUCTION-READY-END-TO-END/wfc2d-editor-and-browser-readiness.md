# WFC2D editor and browser integration verification

## Native source ownership

The previous WFC2D version crate brought 32 source files, 400,088 bytes and 6,710 active lines into one Cargo compile unit. Default admission caps are 32 files, 262,144 bytes and 4,000 active lines. The editor now owns orchestration, its window kind and the dispatch contract. A Fill crate owns the interactive job, trace, fuel and tick publication. An I/O crate owns the existing native codec declaration, picture projection and format exchange. Public editor module access still uses the current single owner of each type, while codec integration tests that compare the artifact declaration run in the editor crate. Shared schema types and embedded schemas retain their source paths.

The normalized WASI evaluator measured the editor at 17 files, 248,316 bytes and 3,860 active lines, I/O at 15 files, 62,464 bytes and 1,132 lines, and Fill at two files, 89,938 bytes and 1,742 lines plus its 3,600-byte tick schema (receipt `20261227T064505554Z-96636-3afgri`). WFC2D workspace lock resolution passed `20261227T064549788Z-97452-sc1t4k`. Bridge lock resolution with the concurrent WFC source splits passed `20261227T064917857Z-3133-1vgwen`. The WFC2D targeted typecheck compiled external and framework dependencies before exiting on my cancellation, which reserved capacity for canonical compilation. There is no targeted typecheck verdict.

The fresh canonical run captured cut `e9b1a1623f79` with 202,101 files and 1,900 MiB. All specific WFC oversized sources identified in the previous cut have been split without changing the configured limits. Canonical run log is under this ticket's generated files.

## Browser entry and local persistence

The held-controls caller matched the peer implementation of `captureEditorInputOwner`. I restored the exact helper from g1-m17 while preserving the live modified Escape and editor-control behavior. The DOM suite passed all four cases, including detached, recycled, and cross-shell panes (`20261227T064840577Z-1962-usztqy`).

The plugin module store worker probe uses its authored acknowledgment schema, bounds registration, readiness and acknowledgment by one deadline, and only registers its dedicated root worker when no existing root registration or controller was found. Four scoped tests passed (`20261227T064840646Z-1963-51h9k0`). The expired handshake cannot register a replacement for an unrelated active worker in these cases. There is no packaged service-worker verdict yet.

Browser keep now writes the named checkpoint atomically with the initial catalogue row under the current tab's writer epoch. The shell attach callback receives the actual binding object. The keep operation observes program retirement at asynchronous boundaries and closes the receipt, releases its writer and removes its provisional checkpoint if retirement follows attachment. Concurrent live source updates added a binding lookup and it was retained. Writer, scope and rollback tests passed (`20261227T065155404Z-7140-0wwx4k`). The existing two-page real IndexedDB probe passed with Chromium (`20261227T065249645Z-8312-beqbqk`) and WebKit (`20261227T065249706Z-8311-0fvmj9`), advancing the writer from epoch 1 to 2, verifying stale refusal and preserving the named archive. These checks cover underlying browser primitives rather than the mounted WFC ShellHost.

The missing Board2d keyboard owner came from the sole available matching caller, g1-m21, SHA-256 `70f455b88b5adec0b2d55ba0805aca19e787f3d777e01476c3644625b759dddd`. The real React entry linked 2,304 modules with zero errors (`20261227T065248833Z-8310-qx7om1`), and the independent esbuild transform visited 2,304 inputs, parsed 2,006 JavaScript/TypeScript modules and recorded zero missing sources or transforms.

## Shared host fixture

The host configuration `oversize.json` test fixture was restored from g1-m03 with SHA-256 `0fa9684cf0bd10a51b1d1aa29bf9ab93479df1315cbbb5a76ce053f6bfb28ff0`. The peer's oversize test body is byte-identical to the live caller. The scoped normalized ordinary closures passed for WASI and Darwin, as did the WASI closure with tests enabled (eight source records, `20261227T065155233Z-7141-zu3j0p`).

### Later verification

After live shared changes, the held-controls capture moved into its editor-input owner and now uses the current nearest panel, shell and dialog ownership contract. The four real DOM tests passed again (`20261227T065955645Z-23623-250fkw`). The existing document title observer is retained under the existing browser-document name owner. The active React distribution linked 2,305 modules with no errors (`20261227T065955588Z-23626-bnmdj0`).

Actual service-worker registration and refusal to replace an unrelated origin worker passed in Chromium (`20261227T070204757Z-38748-6t4drh`) and WebKit (`20261227T070500957Z-51166-2gbksw`). The rebuilt IndexedDB integration probe also verified the retirement rollback removes the checkpoint, catalog row and writer from Chromium (`20261227T070052789Z-30875-eco81z`) and WebKit (`20261227T070130233Z-35023-509t3t`).

The 92-root normalized WASI WFC census passed with zero over-limit roots or unresolved inputs (`20261227T065719850Z-15581-e2olg7`). The canonical native emitter from `e9b1a1623f79` later failed on independently changing shared UI table sources. The new prerequisite recovery and its Rust and SQLite checks are in [wfc-frozen-table-build-recovery.md](wfc-frozen-table-build-recovery.md).

The loader now clears a failed worker-registration attempt while sharing the same in-flight promise with concurrent callers. The actual Hub source kept returning the same failure before this change and successfully retried registration afterward. Five worker tests passed (`20261227T070914366Z-64694-leuenc`). The missing name observer was mounted at the active shell's dedicated name owner with a test that races two catalogue reads and then disposes before a third completes (`20261227T071120115Z-68552-k4bxtu`). Gesture tests passed against the live window-instance attribute (`20261227T071141546Z-69086-ubiojj`). The latest command-drafts owner was recovered from g1-m21 with a matching shell-store caller (`20261227T071811433Z-76789-dlxpwj`). The next World3D renderer source recovery is tracked separately.

Browser startup now allocates a local identity before acquiring its tab claim and writes the initial checkpoint and catalogue row together under that claim after obtaining the program identity. A failed initialization releases the exact acquired epoch and removes only a newly written checkpoint. Existing stored documents remain available through the recovery path. The candidate-only reload runner will exercise the successful startup path.

A refused or failed startup attachment now releases only its own unattached epoch. An already attached writer and any newer claim remain held. Fresh checkpoint retirement during initialization failure occurs before releasing the claim. SQLite independently corroborated the four startup claim decisions (`20261227T074500575Z-53208-k3c17p`). Live React linkage after these changes reported zero problems (`20261227T074500549Z-53206-70i1bu`).
