# Fleet collect repair (2026-12-17)

Paths relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧺️fleet-collect` (`F`) unless noted.

## 1. Class set: one source
Cause: a last-writer-wins clobber. The Dec 15 tree (snapshot `.cache/f/code/.tmp-e48aa0524ea5865b`) had `leaked-images`, `cache-images`, the `pressure` policy and their messages in the schema, the collectors in `🔌️real` and the root types. A later tree built on an older base added `build-outputs` and `repository-partitions` and dropped the former; the catalogue (MCP enum) kept the union.
Fix: `F/🧬️schema/🔣️.json` Policy is the one source (`classes` = routine, `explicitClasses`, `unreferencedPreviewClass`). It now holds both families again (`leakedImages`, `cacheImages`, `pressure`, their messages; request class `maxItems` 10 -> 12). `F/🟦️.ts` derives `FLEET_COLLECT_CLASSES_V1` and the type from it and has the worker pressure relief again; `F/🔌️real/🟦️.ts` has one collector per class (leaked-images with the real attach/detach/holder ports, cache-images with an oversize port built on the elastic image cap instead of the removed budget helpers); `F/🖼️cache-images/🟦️.ts` is the volume-scaled reserve version its test expects. The catalogue `--what` value (from which the MCP tool enum derives) is reordered to the schema order in `⚙️operations/🔣️catalog.json` and both compact runtime forms. Test `F/🧪️tests/class-set.test.ts` + `class-set.json`: schema == vectors, catalogue == schema, the CLI parser accepts every class, the worker owns a collector per class (Ajv validates the vectors).
Class order: unit-cache, content-store, ticket-output, overlays, leaked-images, leaked-processes, cache-images, build-outputs | implementation, stale-daemon, repository-partitions | content-store-unreferenced.

## 2. unit-cache: "Native Cargo collection failed with exit code 1"
The collector ran `repo cache gc --area=cargo-unit-hashes ...` with `cwd = process.cwd()` of the worker service, which is no checkout (`repo` refuses with `No repository found`, exit 1/2, on stderr), and the runner dropped stderr, so the error carried no reason. Reproduced locally with `cd / && repo cache gc ...`.
Fix in `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc`: `🦀️native/🟦️.ts` runs in the given `workspace` (and sets `SEMIO_WORKSPACE_ROOT`), sets `SEMIO_LANGUAGE=en` when the service has none, and reports stderr lines in the error; `🟦️.ts` threads `workspace` through `estimateUnitStorageV1` and `reclaimUnitStorageV1`; `F/🔌️real/🟦️.ts` passes `context.root`. Tests: `🦀️native/🧪️tests/🟦️.ts` + `environment.json`.

## 4. Sealed tests depended on a ticket's generated folder
`🏗️build/🏛️sealed/🧪️tests/🔀️partition/stream-verification.test.ts` and `🔨️modules/🏃️process/🏗️build/🧰️js-runtime/🧪️tests/🦀️.rs` built scratch directories below `GIS-PLUGIN-END-TO-END/🗑️generated`. They use the OS temp directory now.

## Verification
Green: class-set (5), cache-images (11), build-outputs (4), single-flight (5), native (7), sealed stream-verification (1). `F/🧪️tests/🟦️.ts` had 1 failure outside this change (`Invalid resource lease database ... symbolic link` in the overlay custody test, a lease publication race).

## 3. Freeing space: not reached (0 B freed)
Promoted with `SEMIO_REPO_SEAL=promote repo fleet status` (sealed snapshot d447a16520bc; some half-written files of others were held back at their last proven bytes). The sealed CLI and the workers now accept `leaked-images` and `cache-images` (dry run on g1-m08 answered all four requested classes). The running MCP server still serves the old catalogue (enum without `build-outputs` and `repository-partitions`); it needs a restart to show the new set. Use `repo fleet collect` from the shell until then.
Real run `repo fleet collect g1-m08 g1-m14 g1-m17 --what=unit-cache,content-store,ticket-output,overlays,leaked-images,leaked-processes,cache-images,build-outputs` (request ids e1f9db79e3d9, 1c907572d009, 01ae1b66d278): 0 B freed on m08 and m14 (g1-m17 never answered within the wait). Nothing was leaked: images are declared cache images or younger than 6 h, open tickets keep their generated folders, overlays are young or hold the checkout.
After the cwd fix the nested `repo cache gc` now reaches the worker's implementation and fails there for worker-state reasons the collector cannot repair:
- g1-m08: exit 75 `SEMIO_INSTALLED_DRIFT` (sealed closure expects an installed dependency version the worker does not have).
- g1-m14: exit 1, `build:implementation-source` / `The selected tool verification failed` (tools not verified).
Both also stop `cache-images` (it starts the same `repo cache gc`). The replica's own `fleet mesh call g1-m08 collect` freed 5.5 MB: `user-cache` (~18 GB of `~/.cache`) is census-only, build images are held by processes. m08 still has 14.7 GB free (target 40 GiB not reached); m14 and m17 were not re-measured.
Next: repair the dependency/tool state of m08 and m14 (`repo dependencies ensure`, tools setup) and re-run the collect; the error now carries the reason instead of a stack trace.
