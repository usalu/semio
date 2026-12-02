ready to land: /Users/ueli/semio-wave-sp/1201/H413/stage (READY, train checks; typecheck passed on this machine in a land overlay (94 s); the touched test file did not run: land check stopped at the suite-law gate on the 02:15 no-land-check rule)

# H413: tests that shell out to git fail in land overlays

## Finding
A land overlay is a partial clone of the live tree (symlinked folders, no `.git`). Any test that runs `git grep`/`git ls-files` against the checkout root sees 0 files there. The two closure tests failed that way ("expected > 0, received 0") and refused every stage touching 📸️snapshot (H394).

## Fix (stage: 3 files, all under 📸️snapshot/🧭️closure/🧪️tests)
- Test "the policy copies every tracked source folder ...": now a fixture test. The tracked inventory is injected (`references.files` in 🔣️.json, a map path to text); the new Python oracle (🐍️.py) computes the same misses independently (regex + posixpath + the same member rule).
- Test "every Cargo path dependency and workspace member ...": builds a temp checkout fixture (workspace member, wildcard member, path dependency, heavy plugins member, unrelated crate, nested src); the inventory is the fixture tree itself; asserts manifests and sources of owners are in `snapshotEnumerateV1`, heavy and unrelated ones are not.
- No `git`, no live root, no `SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT` left in the file. Oracle JSON is now `{members, missing}`.
- Not done: a live-checkout law ("every real Cargo crate is in the closure") has no overlay-valid form; it must run on the live tree (`repo land baseline` style), not in the overlay. A land overlay carrying a tracked inventory was rejected: the overlay is partial by design (folders symlinked/missing), so an inventory could not be matched by files.

## Inventory (spawn git; tests under 🧰️framework, .🧬semio/🦑️repo has none)
227 files match; 173 are tests. 138 of them create their own temporary git repo (overlay-safe). 35 run git against the REAL checkout (overlay-fragile, they pass only on live):
- 🧰️framework/🔨️modules/🌱️value/♻️retirement/🔓️uncontrolled-owners/🧪️tests/🟦️.ts
- 🧰️framework/🔨️modules/🏃️process/🔖️identity/🧪️tests/🔒️law/🟦️.ts
- 🧰️framework/🔨️modules/🏃️process/🧪️testing/🏖️sandbox/🧪️tests/⚖️law/🟦️.ts
- 🧰️framework/🔨️modules/🏃️process/🧭️routing/🎛️command/🧪️tests/🏠️runtime-store/🟦️.ts
- 🧰️framework/🔨️modules/🏃️process/🧰️tools/🧪️tests/🔌️funnel/🟦️.ts
- 🧰️framework/🔨️modules/🏃️process/🧰️tools/🧪️tests/🔎️resolve/🟦️.ts
- 🧰️framework/🛍️products/💻️os/🔨️modules/🎒️pack/🧪️tests/🪪️single-owner/🟦️.ts
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️produced-outputs/🧪️tests/🟦️.ts
- 🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🧭️journeys/🏃️execution/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📏️capacity/🧪️tests/🔒️exclusive-writer/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🧾️ledger/🧪️tests/⚖️law/🌐️native/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🧾️ledger/🧪️tests/⚖️law/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🟦️typescript/🧪️tests/🧭️bundle-runtime/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚦️ci/🧭️baseline/🧪️tests/🧭️baseline-selection/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🌳️owner-view/🧪️tests/🏝️reach/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🎪️demonstrator-targets/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🧬️generated-imports/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🧾️demonstrator-union/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🦀️rust/📥️intent/🧪️tests/🪢️trim-paths/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🕸️dependencies/🧪️tests/🔬️testkit-feature-gate/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/✂️node-native-typescript/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🔧️build-surfaces/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🔬️workspace-contract/🎨️artifact-path-projection/🔸️authored-draw-residue-recovery/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🔬️workspace-contract/🔬️micro-commit/🔵️harness/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🔬️workspace-contract/🧳️generated-outputs/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🛫️preflight-reference-basis/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🧊️fixture-payload/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🧪️script-async-runners/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🧮️tracked-path-budget/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🧰️toolchain-pins/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🪢️cargo-workspace-root-features/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🧪️tests/🐚️bash-three/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚖️clash/🧪️tests/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧪️tests/🌪️chaos.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧪️tests/🧭️agree.ts

(Some of the 35 only probe `git --version` or fake git; about 25 truly read the real index: law/scan tests of ledger, sandbox, identity, uncontrolled-owners, bundle-runtime, graph-inference, tracked-path-budget, toolchain-pins, build-surfaces, node-native-typescript, bash-three and others. They are inherently live-tree laws; follow-up: inject the inventory as in this stage or run them only in baseline. Not changed here.)
