# WGPU Managed Workflow — 2026-12-01

The Flow component was queued in the rustc scheduler lane with key `procedural-flow-component-prototype-20261201`, peak 4800 MB and the managed capacity/provider envelope. Its pinned prototype descriptor emitter uses binary SHA-256 `bef4b04ad9f7b0ac9b7aa0a70c8ac03e804a72e7ed6e9e79698de962b7a01c95`, receipt SHA-256 `db94bf93b653c7848681d3a7aca2cfe35ed3f95e1d6812f21aaec047890609c5`, and source-index SHA-256 `fbe390e23f0fad1bb4703beac3014301b38f5d343c6ce0bb87d36c0b23be6a8e`. The output is `🗑️generated/codex-components-2026-12-01/wgpu-flow-pinned-emitter.log`. Scheduler status confirmed position 1 behind two active jobs.

The managed provider command inside the scheduler is `repo capacity run --memory=768 --cpu=1 -- repo tools exec --light bun -- <ticket>/native-launch.ts . repo <workspace>/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📜️script.ts component --manifest <workspace>/🌎️hub/🧩️compositions/🌊️flow/🧩️component/📦️packages/🦀️rust/Cargo.toml --published-emitter <binary:receipt:index>` with `SEMIO_WORKSPACE_ROOT` set to the workspace and `SEMIO_BUILD_MODE=prototype`.

After Flow completes, the renderer route is `repo cargo --store=shared --configuration=prototype --parallelism=2 -- build -p semio-renderer-wgpu-component --target wasm32-unknown-unknown --message-format=json`. Select its exact `compiler-artifact` output from that run, verify the `build-finished` result, and run pinned `repo tools exec wasm-bindgen -- <exact-wasm> --target web --no-typescript --out-name semio-renderer-wgpu-component --out-dir <ticket>/🗑️generated/codex-components-2026-12-01/wgpu-bindings`. No renderer output is asserted yet.

The first managed Flow attempt reached source admission, unit 466 of 945, then exited 1: `semio-os-flow-host-session` was 262784 bytes against a 262144-byte boundary. No compiler artifact or component receipt was produced. The runtime lane shortened documentation it had just added to the same crate by about 1 KB. `repo limits` reported 0 over for the session manifest; it did not print a byte count. A second scheduler-guarded invocation with the same pin and `procedural-flow-component-prototype-retry-20261201` key is queued to verify real source admission; its log is `🗑️generated/codex-components-2026-12-01/wgpu-flow-pinned-emitter-retry.log`.

Retry source admission completed through unit 945/945, including the formerly oversized session crate. Compilation and publication remain pending.

The managed retry reached native compilation after cargo-growth admitted 1651 MB of a 3127 MB request. At 23.1 minutes it reported 74 units compiled, 49 reused, and five running on the fleet. No component was staged and no receipt was produced at that observation.

At 48.1 minutes the retry reported 170 compiled, 49 reused, five fleet units running, and no staged component. Renderer compilation was kept behind Flow to avoid concurrent contention.

At 63.6 minutes the build reported 257 units compiled and 65 reused; the component remained unstaged. The renderer command was prepared but not submitted.

At 115.6 minutes the build reported 357 compiled, 65 reused, one fleet unit and no staged component. Renderer remained unsubmitted.

At 147.1 minutes the managed retry reported 448 compiled and 65 reused; no component had been staged. The runtime lane withdrew its tentative cache changes after the build began, so the resulting component, if built, must still be checked for source freshness before it is treated as current.

At 170.1 minutes the retry reported 492 compiled and 65 reused; one local and one fleet unit were running, and no component was staged. The runtime lane withdrew its unproven cache change; source freshness remains a required gate.

At 180.6 minutes the retry reported 502 compiled and 65 reused; no component had been staged.

At 207.6 minutes the build reported 523 compiled and 65 reused. It warned that `semio-hub-flow-viewer-app` peaked at 1787 MB against the 1536 MB library budget; the driver continued into the editor app. No component had been staged.

The managed build also reported `semio-hub-flow-editor-app` at 1800 MB against the 1536 MB library budget; it continued after this warning.

The managed Flow driver reported `526 unit(s), 1 component(s) staged, 11 stage run(s) ... 0 failure(s)` after 14183 seconds, with compiler report `.cache/b/r/m/components/runs/wOI17lo/r/report.md`. Its outer wrapper exited 1 after reporting a concurrently edited profile schema and a retry. Canonical Flow has receipt `🧾️receipt.json`, wasm SHA-256 `f74f7a9596ed6c1562632ac0a289404554f9a46cf2674acfaec9928d5ffbab21`, source tree digest `c1554d7c6c1c8517be1900a02ae9f1d6ceca3668811a96584ac261c7733cc510`, and a localized manifest label. The two known concurrently modified runtime Flow files match their receipt source hashes; full source freshness and browser wire proof remain unverified.

Queued `repo scheduler run --key=wgpu-renderer-prototype-20261201 --lane=rustc --class=compile --peak-mb=4800 -- repo cargo --store=shared --configuration=prototype --parallelism=2 -- build -p semio-renderer-wgpu-component --target wasm32-unknown-unknown --message-format=json` with output in `🗑️generated/codex-components-2026-12-01/wgpu-renderer-cargo.log`. Select the exact artifact from this run only after successful build.

A live SHA-256 comparison of all 6854 non-cache source rows found 18 changed paths; the receipt-bearing Flow package is stale and must not be used as current. Cache rows were not verified in this comparison. Changed paths:

- `🧰️framework/🔨️modules/⏳️async/🛑️cancel/♻️retirement/🦀️.rs`
- `🧰️framework/🔨️modules/◻️2d/🧱️regions/🦀️.rs`
- `🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/📏️physical/🦀️.rs`
- `🧰️framework/🔨️modules/🌱️value/📸️snapshot/👁️read/🪜️staging/🦀️.rs`
- `🧰️framework/🔨️modules/🎒️pack/🔤️json/🛫️encode/🧭️tree/🦀️.rs`
- `🧰️framework/🔨️modules/📐️geometry/🕸️mesh/🦀️.rs`
- `🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️owned/🦀️.rs`
- `🧰️framework/🔨️modules/🧵️job/⚠️failure/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️paged-one-item/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️paged-one-item/🧬️mutation-apply/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/🏭️operation/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/🏭️operation/🫴️record/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/♻️cancellation/📦️lease/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🎞️command/📥️custody/🛂️manifest/metadata.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/🏛️reserved/🪆️child-vcs/📌️checkpoint/🪆️cascade/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/♻️retirement/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🪟️mounted/♻️frontier/🦀️.rs`

The renderer job captured snapshot `00a92e098c4d`; its capture reported two unrelated files moving and warned that the set may mix moments.

Renderer run `wgpu-renderer-cargo.log` reached 252 emitted Cargo artifact records and remains active; no final renderer wasm has been observed.

Renderer run reached 440 Cargo artifact records and remained active; the final renderer artifact and build result were not yet present at that checkpoint.

Renderer run reached 549 artifact records and remained active; no final wasm or build completion was present at this checkpoint.

Renderer run reached 903 artifact records with several units waiting for broker memory admission. It remained active; no final wasm or successful build result was present.

Renderer run reached 1002 artifact records and remained active; no final wasm or build completion had been emitted at this checkpoint.

Renderer run reached 1025 artifact records and remained active; the final renderer artifact and build result were still pending.

Renderer run reached 1048 artifact records with no final wasm or build completion at this checkpoint.

Renderer Cargo completed exit 0: 1102 units, 15 local hits, 1043 compiled here and 44 offloaded. Its exact Cargo artifact is `.cache/b/r/m/u/l/p289b7d/t-ce555540/wasm32-unknown-unknown/prototype/semio_renderer_wgpu_component.wasm`, 149676584 bytes, SHA-256 `0f0535c823decd9769db2d1696171294e085096554ab1727e5ba2f8e109b4ed5`. Snapshot `00a92e098c4d` warned of two unrelated concurrently moving files; source freshness remains to be verified.

The scheduler-guarded `repo tools exec wasm-bindgen` on this exact wasm exited 1: the host warden killed it at 5265 MB against the 4915 MB wasm-tool cap. No bindings success is claimed. Flow was requeued with the same pinned emitter under scheduler key `procedural-flow-component-prototype-current-20261201`; log `🗑️generated/codex-components-2026-12-01/wgpu-flow-pinned-emitter-current.log`.

The raw renderer wasm contains a 61,610,088-byte debug `name` custom section. Ticket input `strip-wasm-name.py` removed exactly that section from the Cargo artifact. An independent retained-byte SHA-256 comparison matched the output (`6d99026b908f2d2c1f9f955f73a355936b665efbd6321862c5cf49e8f2327c0a`), preserving every other byte and the original source hash above. A scheduler-guarded bindings retry uses the stripped derivative with `--no-demangle --remove-name-section`; it has not completed yet.

The current managed Flow rebuild passed source admission and at 57.5 minutes reported 417 units compiled, 317 reused (307 local, 10 fleet), three fleet units running, and no component staged. The stripped renderer bindings job remains queued behind it under scheduler custody. Neither output is asserted current before receipt and source verification.

At 120 minutes the fresh managed Flow rebuild reported 574 units compiled, 317 reused, two running on the fleet and no component staged. The scheduler-held renderer bindings retry remained queued. Source freshness must be checked against the new receipt after publication.
