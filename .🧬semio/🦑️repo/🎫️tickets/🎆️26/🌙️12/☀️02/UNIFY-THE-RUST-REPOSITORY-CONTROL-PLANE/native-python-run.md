# Native Dependency-Closed Python Runs

The public `repo units run --for=python` routes eligible indexed and explicitly scoped physical workspaces through the native runner. The existing owned physical names inventory serves a scope without a Git marker. Indexed roots still use Git's selected membership and ignore rules within the existing inventory bounds. The user can select dependency roots, retain receipts, request JSON and a report file, and set the existing concurrency limit. Registered CPython is identified and prepared once per invocation through its authored inherited-tool policy. Each compiler receives only the admitted sources of its unit.

WIT and Python share the same topological scheduling, content-key calculation and receipt publication. Dependency receipts retain the distinct interface and output closures. An implementation-only change with an unchanged interface leaves interface dependents warm. A changed interface invalidates them. A compiler failure without an interface blocks its consumers. A warm Python receipt reconstructs export names from the captured dependency source only when a cold consumer needs them. The persisted receipt schema remains unchanged.

At most the requested number of independent Python units run in one layer batch. The caller observes cancellation once. Each worker owns its existing Unix process group or Windows Job. A cancelled batch publishes none of its newly calculated receipts, while earlier completed batches remain reusable. The shared runner retains the issued Original or other owning invocation when the native scope cannot be established.

## Verification

The macOS arm64 candidate SHA-256 `05dbe0f01b1e7e3071a03a6b77c4016a8b3a31929f0df0997c15c88bfe6e9e53` passed nine public tests and 212 assertions. Cases covered caps of one and two active compilers, transitive selection, cross-engine warm receipt reuse, implementation cutoff, changed interface invalidation, blocked dependencies, failed receipt replay, exact JSON report rows aside from timings, and Python and WIT standalone action regressions. SIGTERM while both real compilers were active completed below the two-second test deadline, kept the preceding report and created no receipt directory.

The tracked `🐍️sample.py` ran from its actual checkout scope. Its cold native run took 441 ms, followed by 221, 204 and 208 ms warm. The retained engine, driven directly with the same registered CPython and the known one-file inventory, took 151 ms cold and 8, 7 and 8 ms warm. The public native samples include tool identity, inventory and CLI startup. All receipt keys and result rows agreed apart from measured unit time. Warm native runs performed the tool identity probe and started no compiler actions.

The integrated Windows GNU x64 CLI compile check passed. The admitted macOS source cut included 185 files, 2,992,400 bytes and 18,137 active lines, including nine generated outputs.
