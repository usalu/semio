# Retained compiler-store reader for authored release preflight

The compiler owner already retains an in-process store under the exact workspace and build mode. The borrow uses that existing object and enrolls within the native compiler workspace lifetime. It authenticates the invocation, caller control refinement, original store and allocation, checks the backing on entry and settlement, and checks the sealed toolchain generation before and after the callback.

- [Compiler-store owner](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts:195) exports `withExistingRetainedRepositoryCompilerStoreV1`. Its authority comes from the existing retained store scope and capacity borrow. Missing, released, foreign and stale state refuse. The borrow has no provisioning branch.
- [Release handoff](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🟦️.ts:184) accepts a direct live store from its owning caller or borrows the same invocation's ambient release store. It keeps both the existing snapshot and the authored planning operation inside the borrowed phase. The regular installer continues using its own production route.
- [Read-only storage observer](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📥️preflight.ts:23) verifies whether an existing compiler backing exposes a usable case mode. That receipt can establish observed backing. Issuing the complete store requires the original in-process storage allocation, toolchain generation and resource control. A standalone command in a fresh process therefore still needs an owned read-only planner entry point in the process holding those capabilities.

## Verification

- The compiler reader fixture was red before the export existed. Its language-neutral vectors and independent SQLite oracle now pass for missing and receipt-only views, expired or foreign state, stale or cancelled backing, stale toolchain, owner closure during the callback, and successful borrow.
- The release handoff fixture passes for explicit and ambient paths, including refusal before opening a frozen source lane and forwarding the actual borrowed control through the planner.
- Two existing capacity borrow tests pass for authenticated retained frames and pre-callback checks. Scoped `git diff --check` passes.
- Verification used mocked owner and backing ports, plus the existing capacity borrow contract tests. It opened no physical backing, invoked no Cargo, and provisioned no store.
