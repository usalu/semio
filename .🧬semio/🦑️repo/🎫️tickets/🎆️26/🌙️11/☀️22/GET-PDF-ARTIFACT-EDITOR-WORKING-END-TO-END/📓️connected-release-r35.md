# Connected Release R35

## Result

Not complete: R35 is started but, at the time of writing, still queued in the graph service. No Hub build, catalog, journey or export has run, so no product defect was found or fixed.

## Command

Run from the repository root, output to `🗑️generated/r35-connected.log`:

```sh
PDF_CONNECTED_COMPONENT_PROOF="$PWD/$T/🗑️generated/transpile-export-command-gBLwbW/verified-components.json" \
PDF_CONNECTED_SOURCE_ROOT="$PWD/.cache/s/738ecdfe3adf" \
SEMIO_BUILD_MODE=release SEMIO_REPO_SEAL=live SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SEMIO_SOURCE_SNAPSHOT_MODE=on SEMIO_CACHE_BUDGET_BYTES=120GiB \
repo --tool=semio exec --projects=os-hub -- repo ../../../$T/connected-pdf-owner.ts run
```

It follows `📓️r28-connected-release-retry.md` with the verified R33 source cut `738ecdfe3adf` in place of `f7e6222e6d6b`. The activation root comes from `🗑️generated/connected-activation-root`.

## Observed

- The graph service started cleanly (no crash), planned the targets, then the read of the project graph slice waited on the previous service generation (pid 99483, running for 50+ minutes). Only one generation reads the graph at a time. This is the queue, not a failure; it was not bypassed or killed.
- Pre-verification of the R33 cut: 173286 files, longest relative path 197 characters, none above 256. The receipt `🗑️generated/r33-release-source-verified.json` names the staged_birth and plugin hashes.

## Root causes, fixes, files changed

None yet; no files outside this note changed.

## Next

Let the run continue and read `🗑️generated/r35-connected.log`. On failure, diagnose in product code; on success, record the Hub build, catalog signature, two-peer journey and native export evidence.
