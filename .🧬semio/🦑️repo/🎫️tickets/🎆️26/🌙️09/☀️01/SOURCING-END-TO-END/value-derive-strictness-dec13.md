# Value Derive Strictness

The installer reached rustc and failed because both derive entry points imported and called a nonexistent `adopt_serde_strictness`. The existing canonical `agree_with_serde` and its Rust laws explicitly require matching `deny_unknown_fields` declarations on both sides. No authenticated newer adoption policy was found. The orphan import and calls were removed; both paths still execute the original agreement guard.

Scoped limits passed. A ticket source-wiring law passed one test / nine assertions; Ajv and SQLite independently agree on strict-object examples. This is not a Rust execution test. The existing Rust agreement law and the normal installer remain the authoritative compilation checks.
