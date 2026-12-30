# Typed operation child receiving owner

Sealed c mounted 263,711 / 262,144 bytes in the typed-ops guest unit. The original 10,614-byte child-receiving operation only accessed its context through the child member registry. It now belongs to the existing child-turn crate and takes that registry as an explicit shared borrow; the typed context calls it with the original mounted operation, pending publication and turn. The implementation is byte-identical to sealed c after normalizing only the explicit function signature and that registry access. Existing fixture and tests remain in place.

Changed paths under `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations`:

- `📥️staging/📬️publication/👶️child-operation-unit/🦀️.rs`: SHA-256 `4ae9e3ace1c0988faf3eeba1c6cdeaef6eb5396534d2b1e5d0541c8f8891ad31`
- `🧮️child-turn/🦀️.rs`: `27cea05f0e5ae3f235471ba7f20f9aa8381c2ac6aa3d038c8b96cfe668f0b980`
- `🧮️child-turn/📥️receiving/🦀️.rs`: `5125cd0611ad68c80aa809244dde7e025710656a6124bdf5a6f1ac748bd03d70`
- `🧮️child-turn/📦️packages/🦀️rust/Cargo.toml`: `fb6cdcf52491a178dba0acc7ba7285272dd56b06d20f900552e40dcf834bd4cb`

The focused live guard reports 255,284 / 262,144 bytes for typed-ops, zero over, and no near/over findings for child-turn. Every new path resolves. Offline workspace metadata normal/build dependency traversal found no path from the six newly explicit dependencies back to child-turn; the registry borrow is compatible with the source owner trait. This is a source and graph check, not a Rust typecheck. At the last read both live root and Hub locks still lacked the six new edges; managed source settlement is responsible for refreshing them. No extra compiler or browser job was launched.

At 20:48 UTC the root Cargo.lock contained all six new edges; its 709 external dependency tuples remained byte-for-byte unchanged by fingerprint. The Hub lock still lacked the edges at that read; its 772 external tuples also matched the earlier fingerprint.
