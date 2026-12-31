# Model 3721771 descriptor handoff

Generation `3721771cf1ebb87961cf1f1c` has source tree digest `1955461ba9a7772514f8c0dc66ab83a1e5fb3e05ce3d152d92a4d8578453789a`. Its descriptor JSON (860633 bytes, SHA-256 `66652dccbef9e2170519dda8f05aedbef9601ba1398dfd89d304fa4246da65f1`) and pack (252220 bytes, `3fa39685030d156383dfc263f80e6a16ca107205c95df6fd54450e24d54862a9`) exactly match the live authored pair. The failed held 7ab cut carried the older JSON `b40d3b7879c8b715531d9102d04f5c5bfb5c69fa2d8a48699dd174ee80038197` and pack `cb2b675a6632fd38c3fa15055ae1af6b06c1f1c0571c6b8874a000093ef9f7c8`. Neither authored descriptor path occurs in the model's source receipt. The held pair must match separately even when compiler source proof succeeds.

A read-only SHA-256/existence comparison of all 13,191 model receipt rows against the live checkout found six changed present files, with no missing or newly present receipt paths at that check:

- `🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️projection/🦀️.rs`
- `🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/🦀️.rs`
- `🧰️framework/🔨️modules/🎒️pack/🔤️json/🛫️encode/🧭️tree/🦀️.rs`
- `🧰️framework/🔨️modules/🎒️pack/🔤️json/🛫️encode/🔤️text/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/📥️original-media/📖️source-reader.rs`

These observations are not the authenticated `assertComponentCheckoutProvenanceV1` proof; they identify why that proof cannot accept live as it stood. The 7ab checkout was subsequently retired. Another surviving cut (48aa) matches the old model hash for the last file only; that exact delta widens `validate` from `pub(super)` to `pub`, with no body change. It does not match the other five old hashes. Git could not read its baseline object, so no complete old/new API or encoder comparison is asserted. The two changed canonical JSON encoder files mean the newly emitted descriptor bytes must be measured, not assumed equal. The visible 48aa cut itself retains the older descriptor pair and is not suitable for model 3721771.

The supported owner is `🖨️describe/🧩️component-stage/🟦️.ts`: its write mode verifies the emitted pair and publishes both authored files; verify mode refuses drift. Build and describe the new captured source via the normal owned producer, compare the emitted pair to that cut's authored pair under the held proof, and, if it differs, allow the descriptor owner to update the live pair and capture a further source cut. Reuse an existing retained model only after the actual source-row and descriptor-byte proofs pass for that cut. Do not patch a held snapshot or bypass the identity checks. No source or descriptor was changed in this investigation.
