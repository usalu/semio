# Hub Registration Fixture

The active Process descriptor and native registration contain three examples: `demo`, `drilled-plate`, and `concrete-forest`. The prior fixture expected only a count of two. The shared schema and fixture now specify the ordered example IDs, the Rust registration test compares those IDs, and the AJV companion checks them against the active descriptor.

The fixture validates with AJV in strict mode, duplicate example IDs are rejected, and its IDs match the active descriptor. The native Hub acceptance test and companion test require a rerun through the repository test ingress. No descriptor regeneration is required for this fixture-only correction.
