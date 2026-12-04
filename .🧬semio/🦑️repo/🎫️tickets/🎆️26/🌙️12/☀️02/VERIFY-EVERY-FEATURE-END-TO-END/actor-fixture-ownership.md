# Actor Fixture Ownership

Actor receipt owns the unchanged shared escrow/lifecycle and fixed-receipt fixtures under 🎟️retained-turn/📤️receipt/🧪️tests. Actor escrow and guest-codec Rust tests and product receipt, job receipt and interpreter consumers now resolve these fixtures. The shard lifecycle test uses a local independent harness; the repository taxonomy assertion moved from Actor typegen tests into repository generator ownership checks. The job receipt test checks the actual Actor receipt owner and verifies the product facade reexports it.

## Files

- Actor 🎟️retained-turn/📤️receipt/🧪️tests/shared.json and 🧫️fixtures/🔣️.json (moved from plugin reactor call receipt tests).
- Actor 🎟️retained-turn/🪙️escrow/🧪️tests/🟦️.ts and 🎟️retained-turn/📤️receipt/🧪️tests/🔌️guest-codec/🦀️.rs.
- Actor 📮️shard-client/🧪️tests/♻️shard-recycle/lifecycle.test.ts and 🧪️tests/🧬️typegen/🟦️.ts.
- Plugin reactor call receipt tests: 🟦️.ts, escrow.test.ts, lifecycle.test.ts, input-disposition.test.ts; job receipt tests: 🟦️.ts and 🦀️.rs.
- Plugin interpreter tests/🔌️exports/🟦️.ts and runtime tests/🔬️owned-runtime/🦀️.rs.
- Repo library ⚡️caching/🧪️tests/🧬️generator-ownership/🟦️.ts.
- Actor and plugin 📦️packages/🦀️rust/📋️project.json add receipt fixture JSON to native inputs.

## Validation

Focused Actor owner boundary, shard lifecycle, and job receipt tests passed: 3 tests, 6419 assertions. Escrow, lifecycle, input-disposition and interpreter tests passed in the previous focused run; product actor receipt test passed separately. The moved actor taxonomy contract assertions passed independently against the actual manifest and plan. All eight Actor guest-codec Rust include paths resolve. Cargo tests were not run as requested. The repo typecheck was queued behind an unrelated shared-worktree edit-health condition.

An independent rerun of the four declared Actor Bun suites exited zero with 16 passed, one platform-specific skip and 7,035 assertions. It exercises the owner-boundary scan, public facets, codec and typegen surrounding the new fixture ownership.

The declared product-independent Actor strict TypeScript inputs passed after the fixture moves. Its installed Vitest runner, pointed at the authored configuration, also passed all 120 tests in 13 files. The separate Bun stage passed 16 tests with one platform-specific skip. This verifies the TypeScript stages; the native guest-contract retry is separate.

An additional strict no-emit TypeScript check passed for the changed Actor shard lifecycle and typegen suites, repository generator ownership test, and OS product job receipt test.
