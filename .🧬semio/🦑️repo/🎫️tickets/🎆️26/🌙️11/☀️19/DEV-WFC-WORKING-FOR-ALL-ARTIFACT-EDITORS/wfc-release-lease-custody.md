# Repo release lease custody

The release producer imported removed requirePublishedRepositoryLeaseBackingV1. It now retains an existing ambient lease namespace, falling back only to the scoped existing-only strict command lease, and fails before preparing inputs if neither is available. The scope encloses the complete build and publication; standalone frozen-cut preparation is also scoped. The callback uses the original issued control: the ambient owner checks that control before and after the callback, while the strict fallback requires its issued invocation, retains its read owner, and rechecks the same control and namespace identity before release. It does not create, heal or replace the backing. A value wrapper distinguishes successful void callbacks from an unavailable namespace.

Changed paths:

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧪️tests/storage-preflight.test.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧪️tests/storage-scope.json`

Repo light test session 97803 passed 4 tests and 16 assertions including SQLite ambient/strict/refusal cases; pre-change test session 36068 failed as expected. Direct release module import session 94828 printed function. No full repo install or native build was performed.
