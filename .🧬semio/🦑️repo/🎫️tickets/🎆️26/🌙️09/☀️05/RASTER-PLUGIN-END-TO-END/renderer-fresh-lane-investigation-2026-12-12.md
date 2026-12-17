# Renderer Fresh Lane Investigation

The supported playground `--fresh-lane` requests a fresh compiler lane for the selected plugin component, not the WGPU renderer. The playground calls `ensureWgpuRenderer` without forwarding that flag. Its argument parser rejects `--source-cut` together with `--fresh-lane`.

The prepared renderer path does have an internal fresh-lane recovery: `ensurePreparedWgpuRendererV1` first checks the existing publication, then builds in the ordinary lane, then invokes a fresh-lane build only when verification reports the publication invalid. If stale Cargo artifacts pass verification, that recovery does not trigger. A fresh lane is empty, but the Cargo help states that local and fleet unit caches can still provide units, so a lane alone does not establish that the changed units actually compiled.

No supported command or environment switch was found that directly forces a fresh renderer lane while retaining the exact held playground cut. Do not remove shared lane contents or override Cargo target and compiler environment variables. A governed fix needs an explicit fresh-renderer choice propagated into the held-cut renderer build and verification of changed compiler units, or a correction of the freshness/receipt validation that causes the existing recovery path to run. No build was started by this investigation.
