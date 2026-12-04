# CAD cache rollout and signed maintenance preview

## Live verification

- The g1-server cache role started PID 903 on build `fe8afd1511d7`. The replicated checkout had already advanced to `7c7d85395b1d` when sampled. This proves deployment of the observed build, and the newer checkout still needs its own observation.
- An authenticated cache status response sampled 10,641,746,165 free bytes and the same reserve. The transport reported trusted LAN within the group and a sealed cross-group route.
- Signed preview `c0b7a95bd8bb` was accepted by PID 903 and finished after 120,067 milliseconds. Repo verified a signed `failed` content-store result with observed collector PID 903 and a heartbeat 3,317 milliseconds old. The maintenance path produced no estimate. The zero byte field is part of the failure record. Reclaim was deferred pending evidence about the live collector.
- The watcher can accept an explicitly named deployment when its fresh role record shows startup after the source change, even if the checkout has since advanced. Generic waits still require the running and disk builds to match. Four focused watcher tests passed. The previous idle watcher was retired before the replacement submitted its single preview.
- The Pane address run recorded a held source snapshot, `sha256:0fac733973462e7432613cbb492cca353888079bd963899395da446e84bd1878`. Eleven scoped source digests matched. The run has yet to report a named assertion verdict.
- The original CAD Dev launch is still running. A direct HTTP probe to local port 6020 was refused, so the browser endpoint remains unavailable.

## Development speed

- Give CAD a small editor smoke target that publishes its artifact identities and named assertions before the broader browser matrix. Keep the matrix as the cross-platform acceptance gate.
- Show graph checkpoint reuse, pending producers, and resource admission in a compact progress record with stable build and source identities. Persist those identities with test verdicts so another agent can resume from evidence.
- Expose cache collector ownership and phase through authenticated status. Use the same ownership record to make previews coalesce with ongoing maintenance and surface the age of the latest usable estimate.
- Schedule platform preflights independently once their own artifacts and workers are ready. Carry authenticated verdicts separately from best-effort log uploads.

## Active work and timing

Repo is running Dev, the frozen Pane test, and the managed build and platform readiness work concurrently. Further local compilers compete for the same memory admission budget. Recent native attempts were stopped by the resource warden before their named assertions. Delegated slots are unavailable under the current model quota, so the active work uses native Repo commands. There is no reliable completion time while the Dev artifact gates, Pane verdict and browser preflights remain outstanding.

## Follow-up observation at 15:15 UTC

- Dev's live graph resident advanced to 151 completed owner checks, 142 restored checkpoints, 206,427 distinct source observations and 410,329 verified memo rows. The Dev and HTTP observer processes were present, and port 6020 still refused connections.
- The held Pane Cargo stream recorded 28 compiler artifacts and six build-script executions. The sampled compiler messages were warnings and one Rust explanation note. Cargo had yet to finish or emit named assertion results.
- The authenticated fleet observation at 15:15:55 UTC reported free space exactly at the 10,641,746,165-byte reserve, zero accepted CAS puts and 4,473 rejections in the running process's session. The live Linux watcher therefore retained the preflight request. The Windows watcher was also present.
- The cache server starts a periodic host-store watermark enforcement tick. The automatic guard and fleet maintenance pickup both call the CAS collector for the host root. This is a candidate explanation for the signed preview seeing its own process as lock holder. The signed result identifies the process and heartbeat age. Individual in-process flights still need a phase or role identity to identify the holder conclusively.
