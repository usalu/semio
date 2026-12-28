# Ordinary Draw distribution route

The finite Draw browser build reproduced a module load failure before Vite started. The common distribution script eagerly imported the missing pinned local-site owner, while both calls to its guard belong to the separate local-site route. The real issuer and held-source verifier are still absent from the shared checkout.

The local-site class now loads its runtime guard in each native entry before running the build. Its two guard calls remain mandatory. The ordinary distribution path retains its Original, variant, workspace, profile, and artifact validation. Native local-site still requires the missing pinned owner and does not proceed without it.

The distribution selection suite now includes the Draw React release fixture and independent SQLite selection. It reproduced the module load failure before the change, then passed both tests with 17 assertions. The finite browser producer is retrying on the live source.

A concurrent native-site edit changed the proof type to NativePinnedLocalSiteSourceV1 and reintroduced eager loading. The ordinary route was reconciled with the new type. Both guarded local-site methods keep their lazy runtime load. The selection suite passed again, and the next retry reached the renderer linkage check.
