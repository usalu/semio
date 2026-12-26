# 🧵️ One typed-array copy for `list<u8>` in the jco bridge

Patch: `jco-byte-lists-on-l2n.patch` (apply with `git apply` in `/private/tmp/l2n`).

## Cause

js-component-bindgen 2.16.0 emits `_liftFlatList` / `_lowerFlatList` that call `_liftFlatU8` / `_lowerFlatU8` once per byte (each with a `DataView`, a debug-log argument object and, when lifting, a tuple and a `push` into an array copied again into a `Uint8Array`). The bindgen has no option for it.

## Change

`rewriteJcoByteLists` in `🧬️jco-module-rewrites/🟦️.ts`, applied by `rewriteJcoComponentFactory`, so local, remote and staging transpiles get it without new wiring. It is idempotent and throws when the intrinsics have another shape, so a bindgen upgrade cannot silently bring back the slow path.

## Law

`🧪️tests/🧵️byte-lists`: JSON vectors; the oracle is the element-wise intrinsics, verbatim from a real raster component transpile. Compared: lifted values and type, cursor, storage budget, params, whole memory after lowering, coercion of non-byte values, out-of-bounds refusal. 5 tests pass (bun 1.4.2).

## Measured (bun, the two intrinsics alone, 16 MiB, second run)

| | element-wise | one copy |
|---|---|---|
| lower | 561 ms | 0.8 ms |
| lift | 591 ms | 1.1 ms |

The rewrite also applies to the whole unminified raster component (all anchors matched, result parses).

## Unverified

- No component was built, instantiated or run in a browser; the 2.3–5.3 s end-to-end edit time was not re-measured. Its share outside these two intrinsics is unknown.
- Already materialized modules keep the slow path until re-transpiled. The transpile stage cache key includes the rewriter source (`materializationIdentityV1`), so the next build re-transpiles.
- `stream<u8>` (per-byte async generator) is not covered.
- In `l2n` the existing `🧬️jco-module-rewrites/🧪️tests/🟦️.ts` imports `rewriteJcoClockLeaf`, which the source does not export; this predates the patch.
