# Where the resident client writes its log

`sh apply.sh` checks, `sh apply.sh --apply` writes. Order 1, 2, 3 (2 uses the helper of 1).

## 1-test-private-state: tests no longer write into `.cache/f`
a) Cause: the log and the exit rows follow the machine state, which is `<checkout>/.cache` when none is declared. Tests moved only the runtime directory, so sockets went to their folder and `host-<id>.log` / `exit.log` into the real checkout.
b) Repair: `🧫️fixtures/🏠️private-host` gives runtime directory and `SEMIO_MACHINE_STATE_DIRECTORY` together (the existing port, read alike by client and service); the resident tests use it. The product is unchanged on purpose: making the log follow the runtime directory would move production logs into `XDG_RUNTIME_DIR` (memory backed, emptied at logout), against the law in `🪵️host-log`. The Rust client derives no log path.
c) Law: `🏠️private-host` (all paths inside the test folder on three platforms, checked with Python; no test moves the runtime directory and leaves the state in the checkout).

## 2-unwritable-log: a log that cannot be created
a) Cause: `spawnHostServiceV1` created the log folder unguarded; the raw file error reached the caller without `startup`.
b) Repair: `writableHostLogV1` (endpoint module). The start goes on with a log in the runtime directory (the null device if that fails too) and says which path, which system code and what to do, in English and German.
c) Law: `🪫️unwritable-log` (folder without write permission, code cross-checked with Python; skipped on Windows and as root). `🚀️start` injects the new function.

## 3-native-stop
a) `service host stop` is native (`🛑️stop/🦀️.rs`) and in the catalogue; `native-service.test.ts` expects it. The fixture of `native-fallback` was stale.
b) Fixture lists `resident::run_stop` and has a `stop` case.
c) The test also reads the command words from the Rust source.

## Test results (one file at a time, sandboxed overlay, `TESTS OK 2`)
- Proof of the litter, live: `boot-phase` left 6 logs in the checkout host log, `lost-start` 3 logs and `exit.log`, `start-identity` 7 and `exit.log`. Patched: none.
- Patched, all green: private-host 2, boot-phase 3, stall-phase 2, lost-start 10, start 3, unwritable-log 3, native-fallback 2, handover 8, keepalive 8, stall-load 6, late-attach 1, older-service-fallback 9, same-cause 6, key-keeper 8, abandoned-start 5, plan-answered 1, start-identity 7, load-outlives-idle 3, snapshot-read 3, cancel 37, quiet-service 14, capability-token 6, status-deadline 8, all-generations 4, owner-idle 3.
- Red before these patches and not changed by them: reload, host, host-log (see `../service-reds`), supersession-drain 8/1, booking 8/1, command 2/1 (`status prints the running service`, same on live).
