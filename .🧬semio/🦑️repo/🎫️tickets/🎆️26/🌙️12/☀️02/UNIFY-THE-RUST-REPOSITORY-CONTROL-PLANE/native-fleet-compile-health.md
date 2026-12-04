# Native Fleet Compile Health

## Public route

`repo fleet status --section=health` now reads the compile health board through the native fleet library. The normal command preserves English and German text, the optional JSON detail envelope, the text row limit, and the localized store refusal. It uses the existing fleet store path resolution and bounded store gate. The reader validates each producer document against the authored compile health record schema and merges the newest revision. It keeps older origins visible as behind, deduplicates jobs, and resolves conflicting crate rows in favor of the freshest record. It uses the existing fleet deadline and keeps completed reads if another origin delays the result.

The command does not start compilers, alter health records or take scheduling authority. The broader fleet summary, origin-filtered health and the worker readiness section still use the retained owner. The public readiness command is `repo fleet status --section=workers`. On this host it returned 18 partial worker rows in 5.21 seconds. The retained memory and worker readers reached the five-second deadline. Worker readiness and stage history already have a native reader, but the normal public workers section also joins authenticated replica views plus memory, hostname, access, disk, collection and graph mapping records. Keeping that full contract requires the remaining reader work.

## Verification

The public process fixture constructs four real producer records in a disposable physical fleet store and adds one invalid record. An independent SQLite query models revision ordering, distinct job state, coverage counts and freshest per-crate rows. The native and retained first-party commands agree on English and German text and structured JSON after removing sampling clocks. Both refuse a missing store with the same exit and localized diagnostic. Both produce the same empty health selection on the live host, where there are no accepted compile health records.

The final split macOS arm64 candidate is `451fcf93a4f6823e634387f698867f25a7a81af776e77507778bb01560b14afb`. Five warm populated fixture samples took about 69–105 ms on the retained door and 20–28 ms on the native door. First launch of the debug candidate took 1,252 ms. The two live samples varied from 158 to 800 ms retained and 72 to 868 ms native, so these runs establish output parity and no stable live speedup. The dashboard fleet library's health fixture passed. The previous integrated CLI build passed all four fleet tests. The code move also preserved six byte-identical private readiness frames on a physical fixture. [Public process and SQLite verifier](./verify-fleet-health.py)

A fresh Windows MSVC unit graph with physical generated CLI assets puts the final CLI source envelope at 190 of 192 files, 18,478 of 18,500 active lines and 2,889,980 bytes. The reused fleet library occupies 17 sources, 1,909 active lines and 220,134 bytes. This check proves the source envelope, with the generated asset sizes measured from the pinned host build. Runtime execution was verified on macOS.

The current tree also repairs the guarded Bun package's direct dependency on the descriptor-safe workspace reader it already calls. Its two owning regression tests passed.
