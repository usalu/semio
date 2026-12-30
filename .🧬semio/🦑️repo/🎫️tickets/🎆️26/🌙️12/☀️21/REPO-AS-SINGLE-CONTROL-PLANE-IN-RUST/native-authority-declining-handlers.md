# Native handlers that declined on source drift

Follow-up to `native-authority-data-contract.md`: the compiled schema is the authority, data records are the contract.

| Handler | Old compare | Judgement | Now |
| --- | --- | --- | --- |
| `repo tools exec --capture` | capture receipt schema of the tree == compiled, byte for byte | no safety property: the receipt carries `version` and every consumer validates it against its own schema | compare removed, `captureUnsupported` refusal and its texts removed; a receipt of another version or shape is refused by `decode` |
| tool registry observation (same file) | operational fields of the live registry == compiled (descriptions and capacity rules may differ) | real safety property: the compiled registry is the trust anchor for what executes | kept; it is a semantic data check that refuses natively (`registryChanged`, reinstall), never delegates |
| `service host status` | resident schema of the tree == compiled | no safety property; the identity is data of the checkout | revision file list read from the authored schema, as the service's client hashes it; transport errors and unreadable statuses are typed EN+DE failures |
| fingerprint and scheduler worker export (`identity::supports`) | scheduler and queue-view schemas byte for byte | no safety property: versioned worker argument, output shape validated by the caller | function removed |
| scheduler `cancel`, `prioritize`, ticket run, merged test run | scheduler schema bytes, host-capacity `Protocol`, build `hostCapacity`, warden schema | store format, warden publication and top marks are the real properties; policy values are the binary's | `serves` (mode and environment only); refusal before any write of an incompatible checkpoint version or journal event kind, of a fresh warden state the compiled contract rejects, of top marks with another version |

A journal row carries no writer version, so the store's recorded version is the checkpoint `state.version` plus the compiled event kinds. A newer writer that changes the meaning of an existing kind must raise `recordVersion`.

## Tests

* `🗓️scheduler/🧪️tests/💾️store/{🦀️.rs,writers.json,incompatible.json}`
* `🏡️resident/🧪️tests/🩺️status-native/{🦀️.rs,policy.rs,policy.json,transport.json}`
* `🧰️tool-registry/⌨️command/📥️capture/🧪️tests/{🦀️.rs,incompatible.json}`

## Left to other owners

* `🌡️host-capacity/⌨️command` still compares the warden schema of the tree.
* `TOP_MARKS_VERSION` lives in the scheduler's priority writer; the host-capacity schema does not declare a top-marks version.

## Verification state (2026-12-22)

No test ran.

* Compiled including tests: resident client, scheduler identity, build unit exec.
* Never compiled: scheduler command and its tests (`fleet-status-readers` failed first: `format_dashboard_summary`, `DashboardAdmission` missing in `fleet_status::render`), `semio-framework-repo-cli` (exec, capture, script runtime), the merged test-rust command.
* Last run ended with exit 2 (`capacity grant … invalid data`, known tool bug).

Commands (logs in `🗑️generated/`):

```
repo cargo --store=shared --configuration=prototype -- test -p semio-framework-repo-cli-resident-client -p semio-framework-repo-scheduler-identity -p semio-framework-repo-library-build-unit-exec --no-fail-fast
SEMIO_TEST_ARTIFACT_DIR=<ticket>/🗑️generated/test-artifacts repo cargo --store=shared --configuration=prototype -- test -p semio-framework-repo-scheduler-tests
repo cargo --store=shared --configuration=prototype -- check -p semio-framework-repo-cli --tests
```

Build breaks of others fixed on the way: missing `semio-framework-filesystem-workspace` dependency of `run-record`; edition-2024 let chain in `capacity-decision`.
