# Raster fault notices (2026-12-22)

## Confirmed

- Trace: `patch-layer` returns `Fault::from("raster-layer-locked")`, which is code `app.message` with the identifier as message. No table matched, so the React shell showed "The operation was refused (app.message): raster-layer-locked" (`settledFaultNoticeV1`); the wgpu shell showed its generic refusal. Refusals built as `ValueError` arrive as `value.refusal` or `interactive-job.worker-continuation` with message `InvalidValue: raster.x`.
- Notices are declared by `fault_notices()` on the artifact editor or viewer, published into the app definition as `faultNotices`. The editor declared 19, the viewer none. Codes need three dot segments, so `raster-layer-locked` could not be declared as written.
- English-only causes (64-image cap) confirmed. Most of the "226" are internal `raster-store.*` and `raster-map.*` codes.

## Changes

`X` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`.

Framework:

- `🧰️framework/🔨️modules/🎠️kernel/📜️history/🦀️.rs` and `🎠️kernel/🏷️notice-labels/🟦️.ts`: notice lookup also reads the identifier carried in `app.message`, `value.refusal` and `interactive-job.worker-continuation`; a kebab identifier is found under its notice code (`raster-layer-locked` -> `raster.layer.locked`); an app notice ending `.internal.invariant` covers every other carried refusal.
- `🛂️manifest/🔁️host-effects-choices-and-fault-notices/🟦️.ts`, `🛂️manifest/🟦️.ts`: TS helpers and exports.
- `💻️os/…/🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx`: `message` in the fault types; console log when the internal notice is told.
- `💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/🦀️.rs`: a `Domain` turn failure keeps its own code (`raster.import.png`, `raster.import.base64`) instead of being flattened.
- `🦑️repo/…/📢️fault-notices/🟦️.ts` (the `schema fault-notices` gate): follows the same lookup rule.
- Tests: `🛂️manifest/🧪️tests` fixture ("carried table" and 8 resolutions) and TS test; Rust tests in `🎠️kernel/🧪️tests/🧪️fault-notices`, wgpu `🧪️wgpu-fault-notices`, React `🛠️ShellHelpers/🧪️tests/🧪️fault-notices`.

Raster:

- New crate `semio-s-artifact-raster-raster-fault-notices`: `X/🧬️schema/📢️fault-notices/{🦀️.rs,📦️packages/🦀️rust/Cargo.toml}`; workspace member and dependency in the artifact `Cargo.toml`; `📦️packages/🦀️rust/📜️script.ts` package list; editor and viewer `Cargo.toml`.
- `X/✏️editor/🖥️app/🦀️.rs`, `X/👁️viewer/🦀️.rs`: publish the new table.
- `X/✏️editor/📋️clipboard/*`, `X/✏️editor/📤️export/🦀️.rs`: user-reachable English sentences became `raster.clipboard.*` and `raster.export.work-limit` identifiers.
- `X/🧪️tests/📢️fault-notices/🟦️.ts` and `X/🧪️tests/🧫️fixtures/📢️fault-notices/🔣️.json`: fail on any new `raster…` identifier that has no EN and DE notice and is not classified, on a new anonymous sentence, and on a limit number that no longer matches its constant.

## Sizes

Source files reachable from each crate root, tests excluded (own module walk, not the admission tool): editor 220,345 bytes in 15 files; new crate 36,942 bytes in 1 file.

## Test results

- Pass: raster notice test 7/7, manifest notice test 5/5, gate test 3/3, framework-notices test 5/5.
- `cargo metadata --no-deps` resolves the new crate and both dependents.
- Raster gate census: before 21 codes, 18 labelled, 74 anonymous, 80 findings; after 22 labelled of 22, 17 anonymous, 17 findings. All 17 are internal refusals told the generic notice.
- Not runnable: the three React shell tests (`🛠️ShellHelpers/🧪️tests/{🧪️fault-notices,🚫️guest-refusal}`, `🔌️PluginRuntime/📬️typed-result/fault-notices.test.ts`) fail to load on the missing module `../🚚️surface-scene-lanes/🧊️content/🟦️.ts`.

## Untested / for the coordinator

- No Rust was compiled. Build the new crate, raster editor and viewer, kernel, plugin crate; run the kernel, manifest and wgpu fault-notice tests.
- `Cargo.lock` has no entry for the new crate yet.
- Run describe to regenerate `🌎️hub/🧩️compositions/🖨️raster/🧩️component/🔣️.json` (it still publishes the old 19 codes; the gate census did not flag this).
- The test does not scan sentence refusals built with `ValueError` or `refused(…)` that lack a `raster` identifier; those are told the internal notice.
- Inside the raster apps, any carried framework refusal without a notice is now also told the raster internal notice.

## Changes needed in files other agents own

- `paint-stroke/🦀️.rs`: delete the now unused `raster_fault_notices()` (including never-raised `raster.document.too-large`) and fix the `raster_fault` docstring.
- `import-png` / reserved import: none required.
- `patch-layer`, `select-pixels`, `change-layer-blend-mode`, `transform-image`: none required; their kebab identifiers resolve. Renaming them to `raster_fault("raster.layer.locked")` style would be cleaner.
- `🔌️app-assembly`: none.
