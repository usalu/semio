# Test Config Selection Value Contract

The value-derive crate checks the first-party value and serde container declarations at both expansion entry points. Inspection of 724 Rust files with the strictness marker found three apparent one-sided declarations. Two are serde-only helper or handwritten codec types. `ChangeTestConfigSelection` really derives both codecs and had the serde container metadata without the corresponding value declaration.

The existing mutation schema requires the `selected` member, accepts strings and explicit null, and refuses extra members. The serde path already enforces that rule through its custom nullable decoder. The first-party declaration now matches the same camelCase and unknown-member policy and marks the optional Rust field as a required wire member.

The neutral law failed at the missing attributes before the change. It passed one test with eight assertions after the change. Ajv validated the six neutral inputs against the existing authored schema. An independent SQLite JSON query matched all six decisions. The genuine Rust macro and mutation unit tests were not run in this check.
