# repo-mcp:install failure, 2026-12-14

Root cause: the disk filled during the earlier `repo` bin link. rustc exited 0 after only warning
"stripping debug info with `rust-objcopy` failed ... No space left on device", leaving a 2304-byte,
non-executable `repo`. The unit cache published that output (key 2debbf87...), and every retry restored it.
`published/*/release/repo` was then 2304 bytes mode 0644, so the check "Exact runnable published Cargo artifact required"
in `withRepositoryPublishedCargoExecutableV1` (size/exec-bit test) refused it.

Fix: `fullImageStatusV1` in `unit-cache/gc/lane-full/` makes the unit-cache rustc wrapper (`unit-cache/script.ts`) treat
status 0 plus out-of-space output as failure, so nothing is cached. Tests: `tests/lane-growth` plus a vector in `gc/tests/fixtures`.
Purged the poisoned entry and three 2304-byte published dirs.

Result: `repo run repo-mcp:install` exit 0 (log install-final2.log). `repo doctor --only=storage` reported the stale
`namespace-created` journal (line 4); `repo doctor --fix --only=storage` ran `storage-native-journal` (3 items);
a rerun is healthy and `.cache/b/n/m/storage-events.jsonl` is gone (next build starts an empty journal).
