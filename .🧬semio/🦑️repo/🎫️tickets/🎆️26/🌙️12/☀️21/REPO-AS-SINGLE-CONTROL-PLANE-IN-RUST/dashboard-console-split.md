# Console crate split (source boundary)

Install failed: `process.source.boundary-exceeded` for `semio-framework-repo-dashboard` (release closure 39 files, 608993 bytes; limits 32 / 262144 / 4000 lines). The web console was mounted as `mod console`, and the crate's `Cargo.toml` and `Cargo.lock` entry carried none of the console's dependencies.

## Result (measured with the preflight's own closure reader, `rustSourceCountsV1`)

| Crate (`semio-framework-repo-dashboard…`) | Folder under `🎛️console/` | Files | Bytes | Test lines |
| --- | --- | --- | --- | --- |
| (root crate) | `🦀️.rs` | 6 | 26680 | 615 |
| `-console-host` | `🖥️host` | 3 (test 5) | 45282 (53211) | 964 |
| `-console-projects` | `🗂️projects` | 7 | 133119 | 2811 |
| `-console-fleet` | `📡️fleet` | 9 | 73909 | 1576 |
| `-console-kernel` | `🧠️kernel` | 8 | 94151 | 2046 |
| `-console-web` | `🌐️web` | 3 | 22013 | 515 |
| `-console-view` | `🪟️view` | 3 | 102402 | 2195 |
| `-console-terminal` | `⌨️terminal` | 5 | 113758 | 2714 |

Dependencies run one way: host → projects → fleet → kernel → web, terminal; view depends on host and projects; terminal also on view.

## Still over or near the limit in the `repo-cli --bins` closure

Release units (what the install preflight measures): only `semio-framework-repo-test-runner` is above 90 % (14 files, 156710 bytes, 3663 of 4000 lines, 92 %). Nothing else is over.

Test units over a limit (they do not block the release install, not split here): value-retained-clone, filesystem-workspace, value-native-receiver-protocol, value-factory, capacity-ledger, replica-daemon, repo-stage-lock, value-native-encoding, pack-record-retained, repo-test-runner, pack-record-encode-cursor, value-snapshot-projection (all `semio-framework-…`). Within 5 %: value-native-outcome, value-control-contract, value-native-owned, value-persistent, dsl-record, repo-cargo-broker, value-paged-text. `repo-mcp` test is judged by its own 327680 unit limit (32 of 32 files).

Measurement errors (not measured): several test units miss fixture files (`pack-json-core`, `value-native-receiving-original`, `repo-cache-custody`, `job-receiving`, `capacity-run-admission`) and `dsl-record-model` has an unresolved test module `funding`.

Scripts: `measure-source-boundaries.ts` (arguments: cargo metadata JSON, root package, ratio), `split-console.py` and `write-console-crates.py` (one-time, already applied).

## State on 2026-12-22, 04:25 (supersedes the sizes above)

Release / test source bytes against the 262144-byte limit: dashboard 29483 / 42205 (7 / 11 files); host 45282 / 53211; projects 133119 / 133119; fleet 73955 / 73955; kernel 96345 / 96345; web 34337 / 34337; view 102402 / 102402; terminal 113784 / 113784; gateway (Android session) 85104 / 85104. All under 32 files and 4000 active lines.

The console starts with `repo dashboard web [IP:PORT]`, `repo dashboard tui`, `repo dashboard cli …`; `🎛️dashboard/🦀️.rs` mounts `🎛️console/🦀️.rs` and dispatches the three verbs to it. The wiring needs no web manifest change.

No console crate was compiled by this agent: every check ended on capacity waits or on the lock file or manifests being overwritten by the replica. `ensure-console-lines.py` restores the console workspace members and reports the other manifest lines; `check-console-crates.sh` (not yet run to completion) runs it, refreshes the lock and checks the crates.
