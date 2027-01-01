# Terrain editor host test limit

`repo limits` against the editor manifest reports the host test unit at 4,900/4,000 active lines and 286,020/262,144 physical source bytes. The largest portable separate test file identified is the configuration direct-vector suite (209 lines, 14,452 bytes); relocating it alone would leave both limits exceeded. Existing mounted tests are already independent integration targets. Other command tests use private implementation functions and the internal test context, so moving them into integration tests unchanged would require exposing private implementation or a wider structural split.

No source files or manifests were changed; no Cargo build was run. A complete green result still requires a design that reduces the host test unit by at least 900 active lines and 23,876 physical bytes while preserving private API and test coverage.


## Current check — 2027-01-01

The coordinator’s current scoped `repo limits` result reports the host-test closure at 3,981/4,000 active lines and 238,555/262,144 bytes. It is within both ceilings, with only 19 active lines of headroom. No package split is justified by this result. The current separate failures concern standalone Terrain Cargo.lock graph drift.

The standalone lock is `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/Cargo.lock`. A sampled `repo claim list --json` returned no claims but reported 9,282 pending stale entries; `repo claim who` reported granted with 4,639 pending and one unlisted. No lock-specific holder appeared in the sampled lease output, but these incomplete readers do not establish that no peer is writing or replicating the lock. Other observed Trinity and MCP tasks do not by themselves establish lock ownership.

After an owner regenerates the lock, validate its resolution with `repo cargo --store=isolated --configuration=prototype -- metadata --locked --offline --format-version=1 --no-deps --manifest-path ✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/Cargo.toml`, check the exit, rerun the same scoped `repo limits`, and compare the lock hash before and after to detect a concurrent replacement. Offline metadata may fail if the required dependencies are not already cached; distinguish that from graph drift. This audit did not regenerate the lock or run a build.
