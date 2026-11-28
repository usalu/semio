ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H138/stage-1 (gate check pending (train); 9 files: fleet-rehearsal, sdk-foundation-admission test, node-native-typescript product fixes x2, dashboard-control schema, parser-render + parser-projection rename, registry-transient test, executable-owners test; first land check passed debug-lines, dangling-imports, typecheck; later edits not re-checked)

# Result H138 (chunk 4, 54 files)

All 54 red on the real runner (offload census, none green now). Fixed 8 (+2 partial), listed bugs, rest not done (deep Original-custody or untriaged).

| file (under library/) | verdict | cause |
|---|---|---|
| 🏗️build/🕸️graph/🕰️generations/🌐️remote-exchange | bug listed | peer-ahead probe expects negative ms, receives 58197: clock/product contract moved |
| 🏗️build/🕸️graph/🕰️generations/🧩️environment-components | not done | assertion, not triaged (tail cut) |
| 🏗️build/🕸️graph/🧪️tests/🩺️edges-env-heal | not done | edges-env-heal toEqual vs oracle, deep graph domain |
| 🏗️build/🕸️graph/🕰️host/🧪️tests/🌊️wave-prime/🧫️fixture | not done | fixture file, no test of its own |
| 🏗️build/🕸️graph/🧪️tests/🕊️graph-release | not done | size growth assertion, load dependent |
| 🏗️build/🕸️graph/🧪️tests/🕰️generation-protocol | not done | two assertion failures, not triaged |
| 🏗️build/🚀️bootstrap/⌨️cli | bug listed | closed-profile reset: product no longer throws, returns 'dependencies' (4 tests) |
| 🏗️build/🚀️bootstrap/📦️parsers | env | 'Bun published workspace patterns drift: package.json' (replica/overlay) |
| 🏗️build/🚀️bootstrap/🔷️typescript-compiler/🚫️bare-name | not done | not triaged |
| 🏗️build/🚪️door/🚦️startup | bug listed | help command loads 17 modules, budget 16 |
| 🏗️build/🧪️tests/🏗️native | bug listed | inline Cargo profile sections differ from the expected policy |
| 🏗️build/🧪️tests/🕸️graph/📌️pinned-publication | not done | nested handoff under Original control, deep |
| 🏗️build/🧪️tests/🕸️graph/🔭️observed-facts | not done | not triaged |
| 🏗️build/🧪️tests/🕸️graph/🧊️optional-cache | stale:original-custody | 'Nested Original process envelope must preserve its actual parent'; needs shared helper, not done |
| 🏗️build/🧪️tests/🕸️graph/🪤️registry-transient | stale fixed | registry-follow now stops after repairRounds+1 stalls; bound derived from GRAPH_LIMITS_V1.repairRounds+2 (was literal 5) |
| 🏗️build/🧭️invocation/🧪️tests/🌐️single-service | not done | 0 pass; not triaged |
| 🏗️build/🧭️selection/👁️watch | env/bug listed | child writes law-authority.json under an sandbox tmp that the child cannot see (ENOENT) |
| 🏗️build/🧷️format-stamps/🧪️tests/🔁️implementation-edit | not done | 'attempt 6' restart count vs declared pause |
| 🏗️build/🩺️doctor/🧪️tests/🔎️probes | bug listed | lifecycle port lacks resize(): 'given.lifecycle.resize is not a function' (3 tests) |
| 🔍️discovery/🐹️go-layout | not done | canonical Go taxonomy output drift |
| 🔍️discovery/🕸️runtime/🧪️tests/🏗️build-producer | stale:original-custody | 'repo' script exits 1, original authority required; not done |
| 🔍️discovery/🕸️runtime/🧪️tests | not done | not triaged |
| 🔍️discovery/🧾️schema-scope-catalog/🧮️catalog-freshness | not done | not triaged |
| 🕸️dependencies/🟦️typescript/⚙️configured | stale:original-custody | 'Exact Original Graph format owner required': private repository root differs from caller root; not done |
| 🕸️dependencies/🟦️typescript/🔁️verifier | not done | source-import fact drift |
| 🕸️dependencies/🧪️tests/🔬️testkit-feature-gate | env:tooling | 'repo cargo ... metadata' refuses: undeclared original Repo build selection |
| 🕸️dependencies/🧭️direction/🏗️construction/🔑️sdk-foundation-admission | stale fixed | schema is draft-07 now, test compiled it with the 2020-12 Ajv; imports default Ajv. Remaining overlay-only symlink refusal (plugins dir) is the overlay, not the test |
| 🕸️dependencies/🧭️direction/🏗️construction/🚫️resolved-boundary-classification | bug listed | loader refuses root symlink CLAUDE.md -> AGENTS.md ('must not follow a link'), 🟨️.cjs:49 via bun membership listing of symlink entries |
| 🕸️dependencies/🧭️direction/🏗️construction | bug listed | same root symlink refusal |
| 🕸️dependencies/🧭️direction/🔗️relative-closure | bug listed | build CLI closure reaches 4 workspace specifiers (read-plan, platforms, bundle/bun, suites/workspace): boots only with node_modules |
| 🗂️workspaces/🦀️cargo/🧪️tests/🏎️nextest-configuration | env:tooling | 'cargo nextest' not installed on the worker |
| 🗂️workspaces/🦀️cargo/🧪️tests/📥️original-control | stale:original-custody | 7 fail |
| 🗂️workspaces/🦀️cargo/🧪️tests | env:tooling | no test ran, tail empty |
| 🗂️workspaces/🦀️cargo/🧪️tests/🧭️native-discovery | not done | not triaged |
| 🧪️testing/🌱️genuine-birth | env:tooling | genuine run exits 1 |
| 🧪️testing/🏟️fleet-rehearsal | bug fixed | guard compared tmp with the literal 'Documents'; the sandbox puts TMPDIR into the managed cache under the checkout. Work dir now from safeTemporaryDirectoryV1 and checked with managedNativeParentOfV1 |
| 🧪️testing/🐹️go-plan/💾️overlay | not done | two env assertions on zero-touch inherited environment |
| 🧪️tests/↪️rust-divergence-callback | stale:original-custody | compiler ingress needs the repository launcher and an enforcing store |
| 🧪️tests/⏱️process-budgets | not done | native profile route failed (7 fail) |
| 🧪️tests/♻️taxonomy-pattern-compiler-reuse | not done | 2 fail |
| 🧪️tests/⚙️root-script-compiler | bug fixed | two root-script modules both declared top-level function `pointed`; parser-render's renamed pointedDocument (callers in parser-projection updated) |
| 🧪️tests/⚡️production-cache-input-boundary | stale:original-custody | 'Original bounded Nx namespace required'; not done |
| 🧪️tests/⚡️workspace-negation-closure | stale:original-custody | 'Original bounded graph writer custody required'; not done |
| 🧪️tests/✂️node-native-typescript | bug fixed (partly) | TS1294 parameter properties in 3 classes rewritten to explicit fields; first test (git ls-files based native entries) still depends on the checkout git index: left, env |
| 🧪️tests/✍️rust-writable-path-authority | not done | pinned digest of the released checkpoint changed |
| 🧪️tests/❄️frozen-markdown-coordinates | not done | 1 fail |
| 🧪️tests/🌐️registry-import-language | not done | expected throw 'language is not supported' no longer thrown |
| 🧪️tests/🍃️artifact-support-leaf-authority | bug listed | 14 fail: generator preview 'not the exact owner JSON preview command' and payload-schema authority checks |
| 🧪️tests/🎚️tool-configuration-ownership | not done | script no longer contains the route string; playwright 'No tests found' |
| 🧪️tests/🎚️vitest-configuration-ownership | bug listed | pinned digest of a demonstrator config drifted |
| 🧪️tests/🎛️dashboard-control | stale fixed (2 of 5) | schema required minLength 1 for command items but the fixture has the Windows empty `start ""` operand; minLength removed. 3 other failures remain (ordinary build entry etc.) |
| 🧪️tests/🏠️owner-projection-policy | bug listed | pinned README preimage sha of 🧪️test/README.md drifted: current-source approval needs regenerating |
| 🧪️tests/🐹️executable-owners | env fixed | test used the live checkout store/cache; now a private repository workspace and its own bin dir; not proven green (see status) |
| 🧪️tests/👀️readme-reviewed-fixture-inputs | bug listed | same README preimage drift as owner-projection-policy |
