# Native unit observation reconciliation

The 588c retained PDF launch failed during descriptor admission because a completed compiler observation contained `peakChargedBytes` and `pressured`, while the live learned-peaks schema rejected both fields. The sampler owns separate resident and charged measurements; the charged measurement must not be substituted for RSS. This was an owner/schema mismatch, not evidence that the retained PDF product cut changed.

The live native-build learned-peaks schema now requires the nonnegative integer charged peak and boolean pressure indicator. The broker records both measured peaks and marks pressure from swap activity or the declared charged-to-resident policy. Forecasts and final-peak selections use unpressured observations, including the Rust ceiling history and repo peak report readers. The complete prior shape is recognized by its own strict schema and retired on history read; partially upgraded, unknown, and otherwise malformed parsed rows remain errors. No synthetic measurements are assigned to retired rows. The bounded forward-progress calculation still requires the trusted estimate to fit the physical, reserved, parent and total limits.

Changed owners:

- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📒️learned-peaks/🧬️schema/🔣️.json` and adjacent `🟦️.ts`.
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts` and `🏔️ceiling/history.rs`.
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧵️job-slots/🟦️.ts`.
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🎟️capacity/🧮️units/🟦️.ts`.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/⌨️command/📈️peaks/🦀️.rs`.

Updated neutral observation and charged-peak fixtures, the capacity Python oracle and fixture, ceiling-cancellation fixture, and a real history-reader test for old, partial and unknown rows.

Managed lightweight test runs:

- `20261216T153310409Z-60204-xcqhuk`: 46 passed, including strict observation, retirement, independent Python pressure, charged peaks, unit ceiling, job slots and capacity.
- `20261216T153424017Z-60948-virp0j`: 20 passed, including broker artifact journals and ceiling cancellation.
- `20261216T153539034Z-61576-39bbv0`: real history-reader retirement/refusal test passed.

The Rust reader changes were statically audited but have not been compiled in this pass; no heavy build was started. The held 588c launcher must be retried to establish that its descriptor stage now passes; these tests do not establish end-to-end PDF acceptance.
