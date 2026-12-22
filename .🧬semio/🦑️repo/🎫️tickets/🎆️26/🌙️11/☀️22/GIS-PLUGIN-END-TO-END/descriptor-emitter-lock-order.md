# Descriptor emitter prerequisite lock order

## Root cause
`ensureFreshDescriptorEmitterV1` (describe/emitter) wrapped the whole prerequisite in `withRepositoryCacheStoreV1(workspace,"dependencies",...)` only to read `leaseDirectory` and the store's `actual` control. The rank-2 tool singleton `tools:descriptor-emitter:<mode>:<platform>` (`serialize`) was therefore requested while the rank-7 `native-storage-mapping:*` was held shared (logged as an out-of-order request, policy `outOfOrder: observe`). Uncontended it passed. When a concurrent build held the singleton while publishing, the second build waited under the held mapping and was refused after the 15 s grace ("Refusing to wait ... held by process"). Two GIS builds (playground boot and `dev mcp build os --model gis`) could never overlap.

## Change
- `ensureFreshDescriptorEmitterV1` opens no storage store any more. The lease directory is `machinePathV1(workspace,".cache/b/l/m/data")` (same convention as the component driver) and the caller's issued control is used directly. The singleton is acquired with no mapping held; inspection, build and publication open their own stores below it (ascending rank).
- All callers checked: the component driver calls it before opening its `dependencies` store (also via `ensureFreshPinnedDescriptorEmitterV1`), `DescriptorBuildScript` calls it at top level. No caller holds a mapping.

## Files
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/🥾️prerequisite/🧪️tests/🟦️.ts`

## Tests
New test "the prerequisite is ensured without any storage image mapping held...": policy classifies mapping rank 7 and singleton rank 2, a held mapping then singleton request is out-of-order, and the source of `ensureFreshDescriptorEmitterV1` contains no store opening and is called before the driver's store. Updated the managed entry point test (no custody settle event). `repo test_file` prerequisite tests 20/20, request tests 8/8, typecheck clean.
