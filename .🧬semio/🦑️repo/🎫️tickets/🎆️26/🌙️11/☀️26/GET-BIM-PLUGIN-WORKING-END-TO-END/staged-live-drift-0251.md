# Staged live drift review — 02:51 UTC

Read-only in-memory comparison of aj part 06; no stage, live source, queue, or Pages changes. These candidate hashes describe proposed bytes, not a validated release. All comparisons use SHA-256 of exact file bytes.

## React test configuration

Path: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts`.

Reviewed base `57035e03cf116495fbbee2b4165795e74c827f866c2a9b1288fa634b9cc9001d` was reconstructed exactly by removing the sole live insertion `  elementFile("🎛️gesture-bar/🧪️tests/🎛️bar/gesture-turn-order.test.tsx"),\n` from live `aacdac05338d98ed8c21ef5de38134120785270726e0c9bb3c8662e33f13be5d`. Staged object `a3e55acb7f7f328c905dbbe62ca650fc7eacfd7ed31100e2b8a95e7397e3f048` differs from the base solely by adding `  engineSuite("🔁️replaced-document"),` immediately after `  engineSuite("🔔️dropped-host-effects"),`. Applying that insertion in memory to live retains the independent gesture test and yields `c6362cc188c8d7199dc73e04283909c344b472804ce092d51ec3b76210e874d1`.

## Plugin facade

Path: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs`.

Reviewed base `5669d232464c9f336482c6cedf8f7d2ab73913efa3eb9fe68cd56f0a17c248db` is the same relative path under `/Users/ueli/.l/3f08/pool-1`. Staged object `1e4972ff0274efc7b69ee2f899c460bb4f9000f290c55f0d0c589c23ca7b0b41` adds `scene_pages_patched` immediately after `scene_pages_once` and adds `world3d_selection_json_painted` in the world3d export list. Live `b48fea88bf5f377c92d72e717a03be6e418e7371380146f78625f6a1bd6507d3` independently adds `OriginalDownloadPages` and includes `NaturalFilePagedRead` alongside `NaturalFilePagedSource`. Retaining both live exports and applying the two staged additions in memory yields `19087d074275bb3ba608f8364b6e2a6607d0cd4eb749ffa01b7503a59e6b1182`; each replay anchor was unique.

No textual overlap was found. This is not a build, test, complete source-closure review, or evidence that the owners have stopped editing these files. Recheck all current hashes and dependent symbol ownership before any later integration; rerun the relevant tests and release conformance. The four deferred-stage base paths were not audited in this pass.
