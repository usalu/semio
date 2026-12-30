# Scoped Note TypeScript fleet admission

The five-file check covers the shared browser folder endpoint, retained blob effect, Ink canvas host, pointer input and preview host. Three declared worker requests passed argument parsing. Each ended before the TypeScript compiler started.

- g1-m17 reached scheduler admission in `20261228T152323015Z-58391-ph6ypt`. The specific operation reported 1,556 MiB available against 3,072 MiB required, including its admission reserve.
- g1-m22 reached the scheduler in `20261228T152415641Z-63819-y6uqie` and was listed as not serving this operation.
- g1-server was selected after the scheduler listed available headroom. It returned an incomplete checkout-readiness observation in `20261228T152529850Z-71376-62pl80` before dispatch.

General fleet host telemetry did not establish the per-operation capacity, serving state or checkout readiness. The scope remains typecheck-pending. Existing mounted tests and isolated source fixtures establish the behavior covered by their own reports.
