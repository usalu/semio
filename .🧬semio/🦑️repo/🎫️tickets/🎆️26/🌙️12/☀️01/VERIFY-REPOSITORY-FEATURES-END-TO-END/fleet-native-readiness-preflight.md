# Fleet Native Readiness Preflight

The named-worker ZIP attempt returned Incomplete fleet observation before dispatch. The checkout-test replica raises that refusal when its native reader fails to deliver a complete readiness marker. The successful account-level status view does not prove that the offload client received that marker.

This host's readiness selector uses the first installed repo from the account tool directory, then the managed launcher directory. A read-only native worker-read probe against each binary returned no worker rows and no completion markers.

| Installed candidate | Result |
| --- | --- |
| `/Users/ueli/.local/bin/repo` | Exit 1, unknown flag `--read-fleet` |
| `/Users/ueli/.local/share/semio/launcher/bin/repo` | Exit 2, bootstrap launcher only, with the managed installation command |

The current production mechanism requires the full native command that implements this protocol. The repository launcher README names `repo run repo-mcp:install` as the supported managed installation and activation path. The managed installation dry run reached graph source inventory. The host Warden stopped its first graph startup under heavy swapping. The retry reached owner discovery. I cancelled the diagnostic dry run there to free its leases for the native XLSX prerequisite. No launch generation was activated.

After a managed installation, require the account entry to return a readiness marker with `complete: true`, then retry one named-worker ZIP test. If the native reader supports the protocol and still returns incomplete enumeration, diagnose that separately. The current trace does not establish a remote worker defect.

## Read only the named worker for a named request

The workspace prototype executable supports the native worker-read protocol, but a direct probe using its existing origin argument returned eight rows, timed out with exit 124, and emitted no readiness marker. The existing origin argument controls recent-result enrichment while readiness still enumerates all workers. The checkout-test and remote-operation clients also used broad readiness before applying their requested worker filters.

Both clients now pass the named origin and the caller's cancellation signal into readiness. The TypeScript reader adapter requests the native exact-origin mode. This mode is limited to the requested worker and still requires a complete observation of that worker. Automatic placement keeps the existing fleet-wide readiness requirement. The native parser and collector now implement this scope in source. Exact reads use the existing origin validation and worker observation rules. The parser rejects a bare flag, invalid origins, and a detailed status request combined with this mode. Fresh Rust execution and managed activation remain pending.

The named Windows regression failed before the caller change because the readiness seam received no requested origin. It now passes for both checkout tests and catalogued operations, including an independently validated platform mapping and refusal of a different worker. The scheduler integration and need-and-wait suites passed, for six Bun tests in all. These tests do not represent a remote dispatch on the installed host.

The cross-language integration fixture makes the general worker scan exceed its origin limit, then requests one ready worker and one missing worker through the TypeScript adapter and native protocol. On the existing prototype executable the regression failed with no readiness callback, as expected. The new Rust parser and collector laws cover malformed arguments and the complete absent result. Confirming the new native executable requires a fresh build.

The expanded caller, scheduler, ranking, and readiness suites returned 13 passes and three native-reader tests skipped without a fresh executable. The two changed native source files passed `repo limits`.

## Next native verification

The parser and collector are Rust lib tests in `semio-framework-repo-cli`. Both names share the `exact_origin` filter, so the narrow native invocation is:

```text
repo cargo --store=shared --configuration=prototype -- test --manifest-path '🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🦀️rust/Cargo.toml' -p semio-framework-repo-cli --lib exact_origin
```

The same directory's package also produces the full `repo` executable. The managed `repo-mcp:install` target builds and publishes the selected generation, verifies command dispatch and persists the user selection. After publication, set the worker-readiness test's `SEMIO_TEST_FLEET_READER` to that exact full executable and use a ticket-owned `SEMIO_TEST_ARTIFACT_DIR` before rerunning the named observation fixture. No additional heavy native build was started while the XLSX handback compile held its grant.
