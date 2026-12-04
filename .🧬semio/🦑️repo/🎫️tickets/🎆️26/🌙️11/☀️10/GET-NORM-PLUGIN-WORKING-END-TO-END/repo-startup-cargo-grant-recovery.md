# Repo Startup Cargo Grant Recovery

Repo light startup failed because the shared Cargo grant module lacked two exports already imported by Repo. Restored `cargoLockCommandV1` for the documented `update` and `generate-lockfile` resolution commands and `cargoFrozenLockCommandV1` for offline locked metadata (`--frozen` or both `--locked` and `--offline`). The latter examines Cargo arguments before `--` and skips known option values. The previous operational record in `NON-DESTRUCTIVE-HISTORY-EDITING/📓️s2-infra-report.md` describes locked offline metadata as gate-exempt.

The workspace owner referenced a removed launcher schema field. Its offline lock-only decision now uses the shared lock command and flag parser, including global options, option values, and the `--` boundary. Frozen lock commands remain covered alongside frozen metadata, and the concurrent schema's lock command policy is retained.

`repo tools exec --light python3 -- -c 'print("repo-light-ok")'` succeeded. With the managed Python interpreter supplied in `SEMIO_TEST_PYTHON_BINARY`, the existing owner and capacity suites and the new corpus test passed: seven tests and 59 assertions, including independent Python comparisons. A new owner test checks flags hidden as option values or beyond `--`.
