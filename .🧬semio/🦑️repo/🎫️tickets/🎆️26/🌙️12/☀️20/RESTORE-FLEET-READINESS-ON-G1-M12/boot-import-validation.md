# Boot Import Validation

The language-agnostic `boot-import-cases.json` and `boot-import-oracle.mjs` compare five compact import/export and type-only cases to TypeScript’s parser and to the boot parser. On 2026-12-20 at 20:30 UTC, the live boot source passed all five cases through `repo tools exec --light node`; the installed version 56 failed the first compact named export case. This confirms the observed source change fixes these cases but is not a full boot, cross-platform, or release validation. The fixture and third-party oracle must be integrated into the project test suite and the complete entry tests must pass before any version bump is released.

At 20:32 UTC three compact syntax cases were added to the shared fixture after confirming the prior fixture matched g1-server; the Python oracle initially returned empty results for all three and then was updated. All 11 fixture cases now match that oracle. The project test now also compares the fixture with TypeScript’s parser. `repo test-file` run 20261220T203242755Z-45324-8zwmnb is queued behind the readiness install and has not produced a test result.

At 20:33 UTC the same TypeScript-parser oracle was run against the full project fixture and the live boot parser: all 11 cases agreed. This targeted check is separate from the pending full project test and entry upgrade self-test.

At 20:43 UTC a read-only mesh read of g1-server showed the project fixture, Python oracle, and TypeScript test byte-for-byte identical to their local versions. This verifies propagation of these three files at that moment; it does not prove full replica convergence or the project test result.

At 20:44 UTC g1-server’s boot source was version 56 and SHA-256 134fe826f0e596dac886b8bcee1172f9da1aaa806cf93d4525d786ed73f01be4, matching the local source and differing from the installed version 56. This confirms the version mismatch is present in the shared source at that instant; it does not prove a new version is safe to deploy.

At 20:49 UTC TypeScript 5.9.3 performed a strict no-emit semantic check of the added oracle test body with a virtual source file and reported zero diagnostics. This is a targeted type check, not the queued project test.

At 21:19 UTC g1-m16’s installed boot reported version 57, while read-only mesh reads of both its shared source and g1-server’s source showed version 56 with the same SHA-256 134fe826f0e596dac886b8bcee1172f9da1aaa806cf93d4525d786ed73f01be4. A fleet-wide version choice must account for already-installed version 57; do not blindly bump the source to 57 or overwrite the peer installation.


At 01:24 UTC the shared `host.json`, `attest.json`, `newer-code.json` and `sidecar-code.json` records for g1-m12, g1-m16 and g1-server did not expose a boot-version field. The local sidecar record separately reported its ready role current and its agent and health roles stale relative to disk; these are code digests, not boot versions. No fleet-wide installed-version maximum can be inferred from these records, and no boot was changed.
