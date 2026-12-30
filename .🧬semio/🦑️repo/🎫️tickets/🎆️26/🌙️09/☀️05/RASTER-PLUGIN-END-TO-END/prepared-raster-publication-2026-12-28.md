# Prepared Raster session publication

The standalone app switch previously started retirement and published its successor separately. If the lease refused after creation, the shell still published the successor. This was reproduced through the real switch hook for a prepared Raster document and a newly created application instance.

The prepared and ordinary replacement paths now pass their synchronous publication callback into the exact retirement lease. The old owner must still be admitted when it runs. The caller retains cleanup ownership of a prepared instance that was never published, and an ordinary newly created instance is destroyed if the lease refuses. Successful publication still returns while old-instance cleanup runs. The earlier admission owns and releases its own seal, so the switch can no longer remove that lease's seal independently.

The mounted red run `20261228T160555594Z-56484-9so7cs` reproduced all three route regressions. All 37 mounted retirement and application-switch cases passed in live `20261228T160716376Z-58325-bb7zqy` and private successor `20261228T160716527Z-58326-uyfgtw`. The held cleanup case verified that successful replacement publication settles first. The ordinary refusal case checked the exact successor instance released. The tests use the real renderer hook with controlled retirement ports.

This resolves the final synchronous shell publication seam for admitted replacements. The static document's exact native revision still needs to be protected by the worker mutation fence across staging and publication. The worker's exact action, terminal and renderer receipt accounting has focused tests, but no ready endpoint is enabled.

The final mounted reruns passed all 37 cases in the shared repo (`20261228T161257378Z-66849-15wxur`) and all 37 in the isolated successor (`20261228T161257378Z-66850-8sdoet`).
