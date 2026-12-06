# Raster Staged Serve Route

The managed graph-neutral entry is the OS dev script, from `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript`:

```sh
S_OS_PORT=6083 repo ./📜️script.ts serve raster react prototype
```

`ServeScript` requires an existing matching activation receipt containing the raster host row to avoid activation. If that receipt is absent or the host row is missing, it invokes `ActivationScript`, which may compile. It uses a fixed port when `S_OS_PORT` is valid, binds loopback except in a devcontainer, claims an agent-specific instance, stages modules and extensions, and then launches Vite. Existing same-owner live lease is reused. `S_DATA_DIR` affects local document storage only and prevents automatic local-data allocation; it does not select component bytes or activation receipts.

For this workspace the shared receipt is `.cache/b/p/m/browser/prototype/runtime/react/raster/activation/🔣️receipt.json`, and the shared browser package is `.cache/b/p/m/browser/prototype/modules/🖨️raster`. The private serve receipt is `.cache/b/p/m/browser/prototype/instances/<agent-key>/raster/activation/🔣️receipt.json`, beside the private `modules/🖨️raster/🧾️receipt.json`; the serve log reports the exact root. The key is the first 16 hex digits of SHA-256 of the current agent session id. `repo ./📜️script.ts verify-staged --variant raster` is a read-only convergence check for committed descriptor, dist receipt, shared staged receipt and activation membership; it checks all registry rows and may fail on unrelated rows, and does not check the private instance.

This route does not pin a previously retained generation by id. It re-seeds the private instance from current shared module bytes. The seed validates source and staged package digests across each atomic copy, but takes the source hash freshly and does not assert equality with the incoming activation row hash. Shared and private activation artifact hashes use different framing. Verify the desired component receipt (`wasmSha256`, `sourceTreeDigest`, descriptor and profile) and shared package before starting, then verify the private package receipt and bytes after the logged staging step; use the existing Raster receipt verifier. If the desired retained generation differs from the shared stage, no supported graph-neutral selection of that generation was established. Freshness reporting is asynchronous and advisory, not a byte pin.

Evidence: `♻️activation/🌐️serve/🟦️.ts` lines 86–148; `♻️activation/🪪️instance/🟦️.ts` lines 45–55 and 156–201; `♻️activation/🔖️identity/🟦️.ts` lines 8–34; `🔎️verification/🧾️convergence/🟦️.ts` lines 18–48. No server, compiler or source edit was launched during this audit.

## Native authority correction

The standalone OS-dev `serve` command above is not a supported independent Vite launch: the Vite cache calls `requireViteBuildIntentV1`, which requires the original native caller capabilities, and direct `repo` script invocation fails that check. The supported root caller is `repo dev playground raster react prototype`; the generated `@semio-tech/framework-os-dev:dev-raster-react-prototype` graph target is another managed route. Root `DevScript` reads original caller authority, validates requested profile and checkout, opens compiler/cache providers, and invokes the playground owner, which passes the same invocation to `ServeScript`.

The root request parser admits `--published-emitter <binary:receipt:index>`, `--fresh-lane`, and `--source-cut` or a cut digest; it has no serve-only or reuse-exact-staged flag. Normal React prototype startup discovers and checks generated inputs, boot components, support and engines. It skips component passes only when their staged verdict remains prepared; absent or stale components are built and activation can be rerun. A pinned emitter selects boot components, fresh-lane explicitly requests a fresh host, and the source-cut route prepares and builds a cut before its authorized child serves it. The published `serve-hold` helper calls `ensureDevServe`, whose spawn runs the same generated graph target (and applies `--exclude-dependencies` only when `activated` is true); it does not bypass graph contention.

Therefore no public graph-neutral serve-only route that both grants canonical Vite authority and pins an arbitrary pre-staged retained generation was found. The earlier standalone command should not be used. The existing managed root route can reuse a current prepared stage, but does not promise to retain a generation whose current-source verdict is stale. No authority was synthesized and no server or compiler was started during this audit.

Evidence: `repo/🔨️modules/📚️library/⚡️caching/🌐️vite/🟦️.ts:32,104`; `🎛️commands/🛠️dev/🟦️.ts:48–84`; `🎛️commands/🛠️dev/🌱️birth/📨️playground-request/🟦️.ts`; `🎛️commands/🛠️dev/🎮️playground/🟦️.ts:128–181,231–244`; `🎛️commands/🛠️dev/🎮️playground/📸️prepared/🟦️.ts:29–77`; OS dev `🚀️local-hub/🏃️execution/🟦️.ts:460–468`.
