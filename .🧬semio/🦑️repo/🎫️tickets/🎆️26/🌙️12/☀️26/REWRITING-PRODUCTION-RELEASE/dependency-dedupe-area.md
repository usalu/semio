# Dependency dedupe area mismatch

Installed `repo cache --help` advertises `dependency-generations` among dedupe areas, but the guarded preview `20261228T050502368Z-45312-khzi29` refused that name before deduplication. The current authored machine policy `⚡️caching/💾️storage/🧾️ledger/🎚️machine/🔣️policy.json` declares only `bazel-outputs`, `bazel-workspaces`, and `vite-products`. `cacheArgumentsV1` validates dedupe areas against that policy; its current authored operation-catalog help lists the same three. The installed help and executed implementation therefore disagree; current source does not establish a fourth area. Their differing versions or generation cause were not independently verified.

CAS adoption mentions dependency installs, but no dependency-only, scoped dry-run equivalent was established; unscoped dedupe or CAS is not the requested preview. No maintenance operation was started in this audit.
