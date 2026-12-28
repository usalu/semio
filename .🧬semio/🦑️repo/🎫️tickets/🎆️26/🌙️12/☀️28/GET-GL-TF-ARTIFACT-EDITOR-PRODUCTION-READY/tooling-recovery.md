# Tooling recovery

`repo leases status --json --all` identified an existing `repo dependencies ensure` process (agent `codex-17707728`, PID 99549) holding the exclusive JavaScript dependency-build namespace and generation pins. Its reported phase was `dependencies:fleet-pack:213893135:1102/1102`, silent for 64 seconds at observation. Silence alone does not establish a stuck process. Let that publisher finish before attempting another sync or collection.

The official scoped dependency operation is `repo dependencies sync --scope <owner>`; `repo dependencies ensure` installs missing or changed locked dependencies idempotently. Neither was started during this audit. `repo capacity status` still showed memory waiters and a blocked sealed promotion with 21 drifted files, including `bun.lock`. Recheck publisher leases, capacity and sealed state after the existing process finishes.

## Release reuse inspection

`repo release --help` declares only `repo release [--dry-run]`; it does not expose a documented option to select or reuse a previous Rust/WASM engine. The `repo inputs` operation reports the selected task implementation's hashed files, environment, runtime values and external packages, but this inspection did not establish an existing output receipt or exact input equivalence. No release or compiler was started.

## glTF browser inputs

The site registry `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🪪️site/🔣️.json` declares two components for `stdio-gltf`: stdio and stdio-mesh. The static-site `🎛️sites/🔣️.json` requires both components' bridges, JavaScript, receipts and core WASM, plus the mesh descriptor exposing `s.stdio.gltf@2.0/*#editor`. Its glTF entry has no explicit `engines` list. These declarations alone do not prove the browser-build default engine closure or establish an equivalent narrower build and proof chain; no build was started.

## Capacity queue inspection

The current `repo capacity status` lists interactive retained request `3bcccc8534d1379dcffec4aad974bb9d` at 1024 MB with `queuedSinceMs=1798440600000`, and separately lists `root:dev browser-assets release` and `root:dev browser-describe stdio-mesh` at 768 MB each. The native queue evaluator at `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🎫️queue/🦀️.rs` can issue `queue-order` refusals; its TypeScript counterpart documents age and class ordering in `📏️decision/🟦️.ts:298`. The gate documents preserving a returning caller's queue age in `🎫️gate/🟦️.ts:465`, and `repo capacity run --help` exposes `--queued-since`. This inspection does not establish that the authored browser-tools root admission accepts a transferred age or that both evaluators apply identical floor and swap accounting. No request was changed or cancelled.

## Browser preflight observation

The Chrome executable exists at `/Applications/Google Chrome.app/Contents/MacOS/Google Chrome`; no browser was launched. A later lease query no longer listed the prior publisher PID 99549, but PID 1688, agent `codex-17707728`, held the exclusive JavaScript dependency-build lease and reported `dependencies:fleet-pack:9403061:992/992`, progressing. That lease alone does not establish whether the browser-build route will wait. The exact browser-build output path and receipt were not established in this inspection.

## Verified static-site preview

`🚚️distribution/🌐️static-site/🏃️execution/🟦️.ts` reads the supplied `--verified-preview` JSON, verifies the distribution's configured files and required app, packs it, then passes the receipt in distribution scope. `🚚️distribution/🌐️static-site/🟦️.ts:360` compares host, release, qualified paths, byte counts and SHA-256 digests with that receipt; an incompatible preview fails as a changed package. The glTF configured names are listed above. Current bundle output naming and the current output directory were not established, so this inspection found no confirmed missing input or naming mismatch.

## Descriptor compiler placement

`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-describe/🟦️.ts` accepts `--compiler-placement=repository`, removes the option from the component arguments and still invokes `describe` with release profile and browser facet under the original invocation. The placement authority in `⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📍️placement/🟦️.ts` requires an issued Repo launch for repository placement. `repo cargo --help` also declares `--fresh-lane` for shared-store cold probes. This inspection did not establish the product lane key or prove either alternative avoids its lease while preserving identical publication; the existing lane wait should not be bypassed on this evidence.
