# Browser lifecycle follow-up

Read-only current-source review on 2026-12-12. No product or overlay files were changed and no browser or component build was started.

## Retired channel

The current channel adapter marks the plugin-qualified instance retired before retiring its queue and calling the underlying `destroyApp`. `resolveSyncTargetSessionV1` skips retired spawned instances and selects the newest surviving spawned app or the primary session; the archive export path uses that resolver and rejects the host/landing session. Thus the original sequential close-then-export stale target mechanism has a current source-level defense. It does not prove a close racing an already captured export, that all close paths call this adapter, or end-to-end behavior.

The focused existing test was run with `repo test-file` on `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🔶️scope/🧪️tests/🟦️.ts`: run `20261212T215918811Z-20618-u6m24s`, 5 passed, 0 failed. Repo reported all 614 used files unchanged against the live tree. Its 512 MB admitted test covers active, retired, all-retired, no-active and no-session selection; it mocks the retirement predicate and does not execute channel disposal or real export. A current, receipt-qualified full-S I/O matrix remains required to disprove the historical `app-channel.disposed` failure. No additional unverified product patch is justified by the historical log alone.

## Local catalog

The WGPU frame transport still has SHA-256 `424a9e0436a194a88decdd9c283666f60891d51cb735164eef6e2b817785d891`, the exact preimage of the previously staged `🗑️generated/hub-reopen/catalog-boot.patch`. That patch buffers only the latest boot-time catalog snapshot, replays it after successful boot, faults on post failure, and clears on close or failure. Its staged test patch passed the integrated 11-test transport lane on run `20261212T085136987Z-33137-lj1qpp`; details and bounds are in `xlsx-hub-catalog-boot-race.md`. The source race is real, but the historical full-S acceptance used React and an empty React catalog selector does not establish this WGPU race as its cause. Recheck the target and test preimages immediately before any separately authorized publication; the staged patch is not live.

The cheapest discriminating product check is a current receipt-qualified already-running host with a fresh short isolated profile: save one workbook, observe the persistence acknowledgement and document ID/surface, reload, observe catalog boot ordering and read back that exact ID, reopen and assert a known cell. Use the actual renderer’s catalog contract. React `e2e-journey.ts` depends on a DOM row and assumes a new ID; WGPU uses an accessibility mirror, not that React attribute. Without a qualifying host, the focused source tests are inexpensive but cannot prove user-visible persistence. The full English and German journey/history and I/O matrix remain release gates.
