# Compiler image funding audit

Read-only repo cache status at 00:22 UTC reported `hostBudgetBytes: 0`, source `default`, and `darwin-compiler-parent` quota 5394923520 bytes (about 5145 MiB), below the observed requested ~6342 MiB. Products had a 1 GiB quota and ~1.94 GiB recorded use; loose store reported ~181 MiB blocked. Some Rust area measurements were unknown/detached, so this is not a full physical inventory.

`repo cache status --budget=40GiB` previews budget allocation; `repo cache gc --dry-run --reclaim=2GiB` previews eligible reclaim, and `repo cache gc --reclaim=2GiB` would enforce lease-aware collection. The documented collector protects live leases and recently used units, may fall short, and returns idle-image blocks; image owners retain their own lifecycle. A command-local `--budget` applies only to that invocation; `SEMIO_CACHE_BUDGET_BYTES` in the managed build environment or the repository cache-root machine budget file takes precedence over default. Exact funding needed should be previewed; larger budget cannot create physical free space or override the fixed child capacity. Do not clear or manually delete live caches. No mutation or build was run.

The active collaboration agent tree showed no separate running cache worker; other chats are not visible through this tree, so concurrent external work remains unknown.
