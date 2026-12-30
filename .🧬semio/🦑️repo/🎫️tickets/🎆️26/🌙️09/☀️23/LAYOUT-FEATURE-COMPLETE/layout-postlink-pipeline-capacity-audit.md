# Layout post-link release pipeline and capacity gates

Read-only audit, 2026-12-27. No build or source mutation.

## Authoritative phase order

The active command builds Layout's `wasm32-wasip2` Cargo component. The component build then describes the linked bytes, emits the semantic pair in write mode, transpiles the component to browser factories and core modules with the native JCO-compatible owner, optimizes the extracted cores, probes, and publishes them. The optional NodeGraph renderer uses a different compiler and a wasm-bindgen route. Prepared catalogue and session staging precede a distribution that is meant to bundle the newly published guest.

The published Layout transpile receipt records Binaryen 130 and the bounded large-core group (`--dce --vacuum --remove-unused-module-elements --duplicate-function-elimination`) on its primary core. Only the two small adapter cores used `-Oz`. The current policy uses the bounded group at 134,217,728 bytes and refuses cores above 268,435,456 bytes. See `20261227T064756385Z-37746-en0eja` and `20261227T064811721Z-38521-fpa202`.

## Provenance and phase gates

The managed component browser receipt pins the raw component digest, the transpiler identity, and each optimized core's Binaryen binary, version, selected arguments and input and output digest. The renderer-specific wasm-bindgen requirements do not apply to this Layout guest.

The current pinned retry is `20261227T062230158Z-53829-17gzhs`; the original `20261227T024930785Z-93449-ixj27x` failed late in DWG unresolved imports and cannot supply a valid guest receipt. The amended retry uses a different managed source snapshot (`fdfe09c3d889…` versus `c44e416b9086…`), so only full portable unit identities may reuse; the prior audit records only 19 matching units after 68 processed. Do not transplant lane outputs or receipts.

## Warden/capacity signals and safe recovery

At audit time `repo capacity status --json --summary` reported 7,438 MB available, 2,457 MB floor, 1,612 MB headroom, 13 running grants, 4 waiting requests, and `warden.level=danger`, `warden.mode=enforce`. This is a genuine admission warning while the retry is active, not permission to bypass the governor.

The component-pass implementation authenticates a post-link Warden cancellation only when the stage process was signalled, the caller was not aborted, and a matching Warden cancel record exists for a descendant process. Such a failure is wrapped as `HostWardenCancelledErrorV1` and retried through `retryComponentPassWardenV1`, which re-enters the unwound pass after rechecking. `componentStageReplayV1` permits replay only when no `browser`/`complete` stage has published. `cargoCleanupSupersedesV1` requires cleanup to succeed before retry. A compile error, descriptor mismatch, missing prepared tool, failed hash/provenance check, or any post-publication failure is not a Warden retry.

Therefore, if `wasm-opt` hits the Warden cap: preserve the exact run receipt and cancellation evidence, allow the managed retry/replay policy to wait for host recovery, and inspect with `repo capacity status` / the exact `repo run-record show <id> --json`. The lawful recovery is reclaim of settled owner runs through the repository’s own capacity/storage policy; do not kill the active retry, copy partial `.wasm`, promote an unpublished stage, or delete broad cache paths. The implementation’s `retireStaleRunsV1` is the canonical stale-run cleanup path, not manual scratch deletion.

The approved prior managed guest’s optimized Layout core was 197,483,986 bytes and took roughly 1h55 in the recorded release; the current machine’s danger Warden state makes an optimization-phase cancellation plausible. The only safe immediate lever is queue/recovery continuity. The accepted component release path keeps its size-selected optimizer policy. The active retry has no manual optimizer override.

## Recovered duration evidence

The earlier 1h55 figure spans failed optimizer attempts and capacity recovery. The successful standard post-link replay `20261226T224105825Z-70125-p1zap5` reused all 1,275 compiler units and completed 11 managed stages in **698 seconds** from the native-build stage clock. Its previous independent benchmark of the selected large-core passes completed in **40.3 seconds**, with a separate 16.4-second validation. Both figures are recorded in [the original Pages release notes](pages-release.md). The replay also recorded two local stage-cache hits, so 698 seconds is a historical comparison and does not predict the full fresh-pipeline latency. No optimizer override is needed.
