# Draw preview states and release verification

The properties panel shows localized loading and unavailable states for fill and stroke pattern previews. The apply action remains usable in both states. The mounted job publishes each ready preview only to its current visual, preserves completed rows when another source fails, and rearms pending rows after a job retires. A failed scene reports the preview as unavailable. The shared UI fixture records English and German labels.

Thumbnail worker allocation and release now go through the retained work ledger. Work admission counts the worker move into its heap allocation. Sampling uses separately funded source reads, channel accumulation, and output stages, with a regression using 16 work units. Preview demand is bounded by the Draw asset limit. Completed URIs stay with their visual until retirement, so the aggregate can still approach 16 MiB of payload pages in a fully visited maximum-size catalogue. See the [native grant and retention audit](draw-thumbnail-worker-grant-audit-jan01.md).

The final TypeScript scene suite includes bounded PNG metadata scanning and retirement on interruption. The independent Sharp comparison and remaining image pipeline work are in the [PNG report](ts-scene-png-header-bounded.md).

The Draw bridge lock had fallen behind two shared framework packages. Its package entries now match the root lock and its three missing dependency edges match the workspace manifests. The limits check returned zero overages after those updates. Full locked Cargo resolution still needs a successful run.

| Check | Result | Receipt |
| --- | --- | --- |
| TypeScript scene | 134 passed with the final PNG cancellation change | `20270101T075221274Z-27990-7wb89r` |
| Shared TypeScript thumbnail fixture | Three passed | `20270101T075127890Z-52625-k0f3xe` |
| Draw native grammar audit | 22 sources checked, no new diagnostics | `20270101T075221274Z-27987-ohn1zu` |
| Draw limits | Zero overages after bridge lock update | `28981` |
| Release source policy | Six passed | `20270101T075310852Z-98122-wm2ojh` |
| Scoped whitespace check | Passed | `20270101T075221273Z-27991-9mnfj6` |
| Browser journey syntax | Passed | `20270101T075108457Z-32336-k4jfhk` |

At 07:52 UTC both producers and all three downstream release jobs were live. Local memory admission still held the native build and Vite was queued behind it. The fleet store could not be read, and the managed native test observation timed out without a test verdict. The Pages checkout retained its previous preview. Signed browser acceptance and release staging remain pending. See the [release job check](./draw-background-picker-jan01.md) for the chain and the updated run receipt `20270101T075221269Z-27988-igcfzd`.
