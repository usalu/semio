# WGPU Frame Consumers

NodeGraph and the puzzle board now use the canvas FrameGate and RevisionCache with their GPU session. Mutating session access and asynchronous attachment invalidate the revision; successful presentation makes it idle, while an unavailable or deferred GPU presentation leaves it dirty for a subsequent render call. Their existing JavaScript renderFrame return contracts remain unchanged. The cache uses the actual scene revision and holds the scene across deferred submissions.

The repository light Bun test `frame-gate-fixture.test.ts` passed 2 tests and 21 assertions. It executes the actual canvas gate against a neutral JSON event fixture with a SQLite assertion, and compiles the actual extracted consumer render methods against the real gate and fake GPU to exercise deferred retry and revision changes. This does not compile their complete WASM crates or exercise a real browser/GPU. The existing callers must invoke renderFrame again to retry a deferred submission; the unchanged void JavaScript contract does not signal a retry itself.

Changes: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🦀️.rs`, `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🌉️wasm/🌉️bridge/🦀️.rs`, and the ticket fixtures `frame-gate-fixture.json`, `frame-gate-fixture.rs`, `frame-gate-fixture.test.ts`.

## Pending paint work

NodeGraph delegates painting to the DAG host, whose computing and stale transitions progress during painting; its gate receives those live pending flags. The puzzle board scene builder advances opaque scene retirement and can defer rebuilding stale world content while retirement is occupied or reservation fails. The puzzle gate receives the live retirement and fault state so later render calls keep rebuilding while that work remains. The focused extracted-method test exercises both pending paths after an idle frame; both tests pass, 21 assertions. No full WASM or browser build was run.
