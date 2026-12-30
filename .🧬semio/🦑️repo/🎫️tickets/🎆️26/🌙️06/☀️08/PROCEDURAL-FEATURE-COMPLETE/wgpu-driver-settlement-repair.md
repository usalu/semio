# Wgpu driver and settlement repair

The two publication failures were stale fixture assumptions. Descriptor admission now returns an entry without publishing; replacement goes through the atomic batch and checks its exact predecessor. Fixtures exercise those contracts and verify the retired predecessor cannot remove its replacement.

The instance-open failure exposed a missing production export, not just fixture drift. The Wgpu handle imported takeWgpuSettlements but the implementation and scanner observation were absent. Restored a receiver-scoped bounded terminal settlement queue, with strict duplicate-rejecting JSON parsing, typed success-witness decoding, preserved bigint identities, overflow signalling, and consumption by the existing handle. Observation follows download acceptance so a rejected download does not record a terminal early. Updated the timer fixture to hold a stable registry entry identity.

The driver and settlement suites passed 44 tests, run 20261228T061023157Z-14433-8e349e. This includes the existing shared language-neutral Rust/TypeScript settlement corpus, malformed and duplicate fields, overflow, the three failures, and explicit tagged success witnesses. A local repo typecheck was cancelled while waiting for 7,035 MiB; the gate reported at most 4,168 MiB currently possible, so no typecheck result is claimed.

Native ProgramBridge's separate terminal parser was observed treating tagged success witness bytes as unconfirmed; its owner was informed. No native build was run.
