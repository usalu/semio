# Native Receiver and Held Note Audit

The live native diagnostic `🗑️generated/native-after-list-view.err` reports E0061 in `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/📸️native-snapshot/🫴️receiving/🦀️.rs:196`: `Self::admit` supplies five arguments although its current signature requires a sixth JSON read predicate. Cargo reports one error for `semio-os-store-codec-registry`.

The immutable Note cut `/Users/ueli/.l/3f08/c/f76fc2b08eeb` has a different receiver: its `admit` at line 47 has five arguments, and its receiver source contains no `Self::admit` call. Therefore the exact observed mismatch does not exist in that held generation. Its codec manifest selects the codec root, which declares the native snapshot module. The recorded Note Wasm source-admission plan in `🗑️generated/note-stock-loan-owner.err` includes `semio-os-store-codec-registry` as unit 474 of 721, confirming the crate is in that prior plan. This comparison does not establish that the held Note build is otherwise error-free.

Verification was read-only; no compilation or production edits were performed.
