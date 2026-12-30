# Sealed failures, 2026-12-22

Run: `run-sealed-tests.py`, 90 suite files, 519 pass, 0 fail. No type check (tsc needs more than the 1 GB limit). No promotion. `store-trim.patch` still applies (`git apply --check`), not applied.

| Failure | Verdict | Change |
|---|---|---|
| trampoline suite exit 130 | real fault | a cancelled wait between busy promotions went on retrying |
| trampoline "adopts a published green generation" | passes after the changes | none of its own |
| current-admission, import-closure | lost code | `publicationPhasedV1` |
| capacity "quiet freshness check" | lost code | segmented until the live grant is verified; a reuse verdict is refused |
| scheduler-controls, refresh-idle | lost code or never written | non-forced `service host stop` is stored-only |
| host-start-refresh | stale test | `fleet status` no longer starts a refresh (cb12bded) |
| verified-capture, shared-generation "recaptures" | stale tests | exact-source reuse by content (f7277870) |
| shared-generation "one inherited grant" | test reached the real host capacity store | fake capacity port |
| native-bypass | stale test | the check moved to `NativeBuildRoute::run` |
| named-exports | lost code (implementation and test helper) | captured import bindings; one fixture had an invalid regex |
| store "install planning" | real fault | `--dry-run` is not a current command |
| degrade "phased tooling growth" | stale fake | the fake now answers the live read |

Named-export proof over the captured closures of the door and the nine kernels (read-only): 0 rows, peak 790 MB.
