# Frozen Native Release Fixtures and Fleet Preview Diagnostics

The frozen release test previously appended arbitrary text after a file magic. The durable Mach-O validator correctly read those bytes as invalid load-command metadata and rejected the result. The test corpus now contains three actual linked executables with their byte counts and SHA-256 digests. The default tests decode them with the standard library, check all three through the production validators, and publish the platform-matching executable through the unchanged release path.

| Platform fixture | Linked format | Bytes |
| --- | --- | ---: |
| macOS | arm64 Mach-O with an ad-hoc code signature | 16,800 |
| Linux | x86-64 ELF | 896 |
| Windows | x86-64 PE32+ | 1,024 |

LLVM’s separate file reader accepted the executable headers and sections for all three formats. Apple codesign verified the arm64 signature, and the fixture returned exit 0 on the host. The full seven-test release suite passed both with the linked fixtures and with the optional native compiler path, which also runs the freshly compiled artifact. [Fixture generator](build-release-native-fixtures.py) · [Independent inspection](🗑️generated/native-release-fixtures) · [Default release suite](🗑️generated/routes/release-native-fixtures-green.log) · [Real compiler release suite](🗑️generated/routes/release-native-fixtures-compiler-green.log)

The live signed unreferenced preview previously returned a generic timeout after 60.375 seconds. That deadline wrapped a collector lock wait configured for 120 seconds, and a previous signed preview observed an active guard-admission lock. These facts establish competing deadlines. They do not establish which phase held the earlier request.

The scoped preview now waits up to 10 seconds for the ordinary collector lock and starts a separate 50-second cooperative deadline only after actual lock acquisition. An unavailable lock uses the existing signed lock observation. A scan that reaches its own deadline returns a typed bilingual refusal. Withdrawal still cancels the scoped operation. Existing collection and lockless guard-sweep behavior is unchanged. The Fleet and withdrawal suites passed all 40 tests, and the physical CAS regression verified that a locked scoped preview starts no scan. [Fleet suite](🗑️generated/routes/fleet-unreferenced-phase-green.log) · [Physical lock test](🗑️generated/routes/fleet-unreferenced-phase-lock.log)

A second physical-store probe kept the concurrent collector lock active through the entire signed-owner wait policy. The scoped owner returned a lock observation after 10.004 seconds, identified the actual lock holder and its role, and retained the stored object. This reproduced the separate lock outcome without waiting for a scan deadline. [Physical owner probe](🗑️generated/routes/fleet-unreferenced-phase-physical.json)
