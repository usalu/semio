# Machine State Exports and Scope

The live resident host imports `machineResolvedPathV1` and `machineStateIdentityKeyV1`, but the TypeScript owner lacked both exports. The private path resolver also ignored the caller's explicit environment. Existing JavaScript and Rust implementations already described Products-only and separate Dependencies state, including combined service identity; their shared protocol schema had lost the associated constants. The Rust suite also referenced a missing neutral Dependencies fixture.

Restored the scope constants and TypeScript implementation using those existing laws. The resolver accepts an explicit environment, retains the shared snapshot authority, keeps unrelated state in the checkout, and rejects invalid scoped declarations. The identity distinguishes whole-state, Products, and Dependencies ownership. Added shared TS/Rust Dependencies routing vectors, including Windows cases, and prepared an independent Python pathlib oracle.

The existing TypeScript transpiler reports zero syntax diagnostics. No runtime, Python oracle, Rust, or live promotion verdict is claimed: the managed Dependencies owner is still recovering the repo door and no competing commands were started. Run the existing machine-state tests, the ticket oracle and the live promotion after dependency recovery.
