# Host utility execution identity

Two authenticated retained partition groups can have the same door and different usable utility kernel snapshots. The actual graph host runs the utility kernel, so door-only socket identity allowed a client to connect to the wrong host generation. Retained checkout inspection 20261227T080957987Z-30480-s9a5yo found three such utility versions; 20261227T081335700Z-57008-e1xfhw reproduced the collision.

The endpoint tag now binds checkout, machine state, door, and SHA-256 of the authenticated utility kernel pointer entry, snapshot digest and loader digest. The raw door remains the implementation identity used for sealed reload and pointer comparisons. The descriptor schema carries the execution digest; status reconstructs and checks the matching endpoint, fallback filters to the same execution, and retirement can target that exact execution. Sealed plan storage uses the endpoint tag to avoid sharing memoized plans between utility generations. Unsealed identity remains available without a partition pin.

Replacement starts a successor with JSON output of its verified host identity, then probes the specific returned execution. Invalid or mismatched identities fail closed. No existing shared service was restarted or stopped.

## Evidence

- Synthetic admitted partitions and cross-execution fallback: 20261227T082824073Z-60193-kz8tt4.
- Two actual retained utility versions, separate test-owned services, SQLite digest oracle, read-only status discovery, retirement of only one service, and a supervised subprocess exercising real host-start JSON and successor confirmation: 20261227T083648841Z-25387-fh60uq.
- Reload identity red test: 20261227T082602568Z-38771-5xxzy2. New positive and refusal cases: 20261227T082824073Z-60194-edd1u7. Existing replacement process tests: 20261227T082741812Z-53650-wo9m0a.
- Partition worker custody regression: 20261227T082627492Z-42469-4v07r0, 11 tests.
- Parent observed the immutable release host descriptor with execution 7fe9e354… and a planning client. This proves one captured startup path, not the new successor-output path.

## Verification limits

The initial reload suite 20261227T082705938Z-48307-tzrybk was cancelled after an endpoint mismatch between its fixture service and client. The fixture now binds both to the same temporary workspace. The complete rerun 20261227T082957919Z-73999-lcizv9 had 12 passing cases and two failures: a silent plan ran for 4.0 seconds instead of being cut under 3.5 seconds, and replayed detail returned answered instead of cut. These are drain-stall behavior failures; basic reload, long-plan drain, standing grant, blocked successor, replacement, and sealed identity cases passed. The supervised successor subprocess connected to an already-running test-owned service, so it does not prove a detached service launch. Source capture and a fresh canonical build are not claimed.

The relevant source is the resident host endpoint/schema, client plan routing, read-only status, host start and reload, host composition plan-seal directory, and the host command wiring. Test inputs remain in this ticket.

The two reload test failures described above were resolved against the established consumer-custody contract; see [host-drain-custody.md](host-drain-custody.md).
