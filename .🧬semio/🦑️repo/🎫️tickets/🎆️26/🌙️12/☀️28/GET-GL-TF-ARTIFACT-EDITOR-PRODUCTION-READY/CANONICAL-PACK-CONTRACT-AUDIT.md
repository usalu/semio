# Canonical tree to borrowed Pack references

Read-only trace for the canonical-pack adapter repair. The canonical source contract is `🧰️framework/🔨️modules/🎒️pack/🔤️json/🛫️encode/🧭️tree/🦀️.rs:42–50`; its node variants and canonical scalar spelling are in `.../🔣️scalar/🦀️.rs:6–48`. Borrowed projection views are declared at `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🛫️encode/🦀️.rs:18–28`.

`ArtifactCanonicalJsonText::Octets` and `PrefixedOctets` are padded base64 text, not raw UTF-8 or intrinsic byte values (`.../🔤️text/🦀️.rs:13–20,48–69`). Existing store integration tests in `🏪️store/🎮️one-item/📬️publication/📥️lifted/🧵️operation-wire/🧳️receiving/pack-value.rs:83–199` require octet-backed object keys to be refused, compare nested/tagged borrowed encoding against owned Pack bytes, and check borrowed contiguous string identity. The tagged-field path only accepts `IntrinsicText`.

Intrinsic `Number` holds u64, i64 and f64 (`🌱️value/🌳️intrinsic/🦀️.rs:14–18`); arbitrary i128/u128 values cannot be cast through f64 without loss. U64Text, I64Text and F32HexWord canonically produce quoted strings, so treating them as numbers changes semantics. A borrowed view cannot return a newly formatted ephemeral string; without a separately owned/lazy representation these forms should be refused rather than silently changed.

The repair owner received these paths and constraints. No product file was changed and no tests or build were run in this audit.
