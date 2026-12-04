# Result H484: Rust gate classifier compares signatures

Root cause (rust-change/🟦️.ts + 🔭️surface/🟦️.ts under 🏗️build): `rustClassifyV1` decided "interface change" with the compiler-level `interfaceDigestV1` (bodies of generic/async/impl-Trait functions count) and the surface digested whole item text including bodies, and a private `use` counted as an item. A removed `[TRACE]` print in such a function, or an unused import, therefore changed names (5 / 84) and put the 3,619-crate closure in scope.

Fix: the surface digest of an item now omits every function body (also inside impl, trait, mod), starts at the visibility/modifiers and includes attributes (derive, cfg), private `use` is not an item, and `rustClassifyV1` is body-only unless a changed name reaches an exposed item or the glob re-exports differ. Fixture rows (generic/impl-Trait/async/impl-method bodies, signature, derive, visibility, private import) with the Python oracle (regex signature parser extended), plus a classifier test.

Verified with H475/cls.ts on the real stages: H388f3 plugin-runtime-ops bodyOnly=true names=0; H388f4 plugin-reactor-lifecycle bodyOnly=true names=0 (after also dropping private `use` items). `repo test-file` on the rust-change test: green. tsc: only the existing bun-types `import.meta.dir` noise.
Stage: /Users/ueli/semio-wave-sp/1201/H484/stage (5 files). Queue: H484 first, H388f3/H388f4 depend on it.
