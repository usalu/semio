# Native Broker Heartbeat Evidence

The stale test assertions used schedule, which now returns unit. They call reschedule, whose boolean indicates whether a unit started; the test name states that law.

The live broker root SHA-256 was 70e9da04fa64771666ee10d4ab6193ba091d6729e3b4b7d141af809dff73d0ca, matching the q7 frozen root. The live test file SHA-256 was 43ab3e48a1c5c92c782888038e1ba3e16e5efc0705a08721ebe536a388d0d577. The ticket helper native-broker-live-q7-probe.py selects live source and q7-emitted archive identities with dependency sidecar verification and file identity rechecks.

Run 20261216T222030354Z-65850-vj95ya passed tests::socket::heartbeat_keeps_an_admitted_booking_and_malformed_heartbeat_releases_it (1 passed) on macOS using pinned nightly and the installed macOS 26.5 SDK. The corrected reschedule test compiled but was filtered out. Earlier run 20261216T221917435Z-63603-g6r8rb failed to link using SDK 27.3 because rust-lld could not parse its TAPI architecture. No Cargo build ran.

## Apple SDK Selection

Native Cargo sdk-environment/🦀️.rs and its TypeScript counterpart normalize away SDKROOT when it resolves to the current versionless default SDK, preserving a deliberate different versioned SDK. SDKROOT participates in unit-cache keys. The private installer proof sets SDKROOT when given --link-sdk. The q1f56a7 producer log does not report an SDK choice, so it does not establish a 26.5 pin.

A small link of a trivial program through the same actual compiler, linker and SDK environment before a release or installer would detect this class of mismatch cheaply. The direct q7 probe specifically establishes that the pinned rust-lld rejects the installed 27.3 TAPI and succeeds with 26.5; it does not establish which linker ordinary Cargo uses or that its release link will fail.
