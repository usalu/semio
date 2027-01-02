# Station preview per-key work contract

The native scanner needs to parse an EPW line up to 4096 bytes as one bounded step. The previous Energy command factory announced only 128 work units per step. The mounted typed-operation driver caps each worker call to the registered per-key contract, so Denver's 173-byte hourly rows could not advance (20270101T082914413Z-46110-q444i6). The standalone scanner tests using 8192 fuel did not exercise this route.

ToolJobFactory already provides execution_contract_of for each key. The existing factory and registration are preserved: only read-weather-station now declares 16384 work units per step, sufficient for a full 4096-byte line plus page search/copy and bookkeeping. The bounded-first-step proof uses the same keyed contract. All other fields, including raw/output limits, decoded items, 7500 microsecond ceiling, cancellation, freshness, and the factory's owner/tool identities are inherited unchanged. A linked read uses the same action and hence the same larger turn budget, but its reducer and host resolution path are unchanged.

The neutral fixture and schema precede the projected Rust test, which asserts the per-key contract, exact single station key, headroom and equality of every non-work contract field to the existing baseline. Ajv validated the fixture and inspected the keyed source route (20270101T083226104Z-64611-rfvg6s). Rust grammar passed for the two changed owners and native test (20270101T083157938Z-62180-5211u2). The native test and full editor command pipeline have not run under the held native queue. In particular this per-step repair is not proof of total stock sufficient for every admitted 8 MiB file; arbitrarily many blank records are accepted and can produce many more turns than 8760 hourly rows, so real total-source budget and an extreme-input boundary law remain necessary.

- 🎛️retained-commands/🦀️.rs: 41bce99a60db72a5fa49279a42b343884ade855441170c8fedb19b136499829d
- 🖥️editor-impl/🦀️.rs: 2d96f039d04c83906b38cb29038222d1ddd304ff7d2eb0e90c770d5a1426143d
- 🎛️retained-commands/🌧️station-contract.json: 5e1ec5b5725c8e29377f47c3ea03fd8044c031f297d8931d747785293c27fefc
- 🎛️retained-commands/🌧️station-contract.schema.json: fe1336b86deec9529d469105b3b05bd4d701413c2d05c742420dade4a2ec2437
- 🎛️retained-commands/🌧️station-contract-test.rs: 0f2c32b690067569929117178b7b949d13c500301d8ea8bb4fc890f713406d6c
