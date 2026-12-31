# Afternoon release receipt inventory, 2026-12-30

Read-only physical inventory at 16:06–16:07 UTC, covering retained local component runs and the products mount. No release queue or product edit was started.

The component run directory `/Users/ueli/.l/3f08/x/p-16c1dec9/m/components/runs` currently contains only `wns1t5V` (directory mtime 06:14:01 UTC), `wpzLMQx` (06:31:56 UTC), and `wIkXXFz` (06:33:46 UTC). Each retains `r/report.md`. These are the previously documented Stdio attempts; no new run is retained in this directory for 08:34–16:04. This is a bounded local inventory, not proof that no other machine or relocated store did work.

The products mount path `/Users/ueli/Documents/semio/.cache/b/p/m` was an empty, non-mount directory at 16:07 (`Path.is_mount()` false, zero children). Its sibling `fixed.dmg` and `image.json` remain present. Consequently the path cannot currently be used to enumerate `.c/<install>/completion.json`, `.r/<install>/receipt.json`, descriptor pairs or retained renderer/font artifacts; empty mount contents do not prove the image lacks them. The 07:49 renderer/font physical evidence predates this unmounted observation. Reinspect through the registered products-store owner when mounted, without mounting or modifying the image independently.

The ticket generated root has no top-level directory containing candidate in its name. Existing `release-smoke` and `receipt-core-measure-test` are recorded synthetic verification, not a released candidate. The Pages root `index.html` and `release.json` have modification times 2026-12-27 00:43:01 UTC; timestamps alone do not prove byte identity. No newer correctly linked and optimized three-plugin release was identified in the bounded paths inspected.

To qualify a candidate, the owned producer must publish the exact three-member Energy, Stdio Binary and Stdio completion roster for one accepted source digest, with linked component hashes, descriptor pairs, browser receipts and optimized core hashes. The local bundle, browser acceptance v7 and retained-tree upgrade v2 then remain required. Continue the already owned session 70311; do not infer publication from artifact or timestamp alone.
