# Archives with members above 4 MiB: plan (2026-12-23, framework edit, on hold)

`A` = `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive`, `L` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗄️document-archive-load`.

## Today (read in code)

- `A/🧭️reopen-route/🦀️.rs`: up to 4 MiB contiguous, above only if the last byte of the file is 0, otherwise refused.
- `A/🛬️ingress/🦀️.rs` (`PagedDocumentArchiveIngress`): receives parent Pack and history in 4 KiB pages. In phase `Members` it accepts exactly one zero byte at the end and refuses anything else.
- The last byte is only a hint. An archive with members whose last envelope ends in 0 is sent to the paged route and refused there. No data is damaged, but the user sees a format error instead of the size message.
- The wgpu shell (`kept-open.rs`, `read_kept_archive`) uses the 4 MiB constant directly as its read limit and reads the kept archive into one buffer.
- Member layout after the parent pair: varint count (at most 1024), then per member a varint ordinal, four strings for the reference, four for the owner, slot and child id, and a length-prefixed envelope Pack.
- Fixtures disagree: the route fixture refuses "large with members", `L/admission.json` expects acceptance. Its test checks constants only.

## Change

1. `semio-os-channel-archive-ingress`: replace the `Members` phase by member count, ordinal, the ten strings, envelope length and envelope body. Strings are bounded and contiguous, each envelope goes into its own `DocumentArchivePages`. Every step pays for one allocation, one framing byte or one bounded fragment, as the parent does. Count, ordinals (unique, contiguous), empty envelopes and the total extent are checked while receiving.
2. The verified parent becomes a verified archive that hands out parent pages and members together.
3. `semio-os-channel-archive`: the route depends on extent and version only. The `last` parameter and the hint disappear.
4. `L`: take members as pages instead of `Vec<u8>` envelopes. The existing per-member decoder already works in 4 KiB pages. This crate (`document-media`) must not grow, so the page adapter lives in the ingress crate and the contiguous copy is removed here.
5. wgpu shell: read a kept archive above 4 MiB through the paged source instead of the constant limit.
6. TypeScript hosts: no selector was found by search; check `transfer-checkin-tutorial` and `document-transfer-tabs`, which name the size refusal, before editing.

## Tests

- Extend the route fixture: large with members is paged, whatever the last byte. Align `admission.json`.
- New neutral fixture of archives with members (0, 1, several, 5 MiB envelope described by length and seed, last byte 0, duplicate ordinal, empty envelope, truncated, trailing bytes). Rust and TypeScript read the same cases, and the TypeScript encoder builds the archives the Rust receiver reads.
- Equality: a small archive received in pages gives the same parts as the contiguous decoder. SHA-256 is checked against an independent implementation.
- Cancel at every phase retires all pages.

## Open

- Crate sizes were not measured reliably; measure before writing.
- Peak memory of several large envelopes together with the parent belongs to the wasm measurement.
