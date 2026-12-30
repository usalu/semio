# Assembly JSON transport

The neutral fixture uses canonical JSON binary64 words as lowercase hexadecimal strings. The snapshot TypeScript model's parseRemodelingComponentAssembly is an owned-value admission API: its IEEE bits are bigint. Feeding JSON straight into it bypassed the established JSON transport decoder. decodeRemodelingComponentAssembly now lives beside decodeRemodelingSnapshot and converts the declared JSON representation into the same owned value used by the model parser. No rotation ordering changed.

The existing JSON transport suite now exercises the authoritative Ajv schema, the shared fixture, JSON-to-owned decoding, owned admission, exact WXYZ identity and translation bits, malformed structure, and direct JSON rejection by the owned-only parser. The existing Rust fixture law decodes the same fixture with the project JSON codec. The Ajv fixture check passed. The repository test-file request passed both transport tests (2 passed, 0 failed); the tool reports its 400 inputs unchanged after the captured run. Native Rust execution has not been claimed.

The coordinator independently ran the JSON decoder followed by the owned parser in Bun: all 20 exact bit words matched the neutral transport and a missing mesh was rejected.
