# Hub Document Administration Source Admission

Document routes now reexport the existing semio-hub-admin-routes crate instead of compiling the administration source as a module. The manifest declares the dependency and propagates its testkit feature, including for document-routes unit tests. The handler source and public module path remain unchanged.

The prior native capture counted 269060 bytes and 15 files. The existing administration source measures 41784 bytes; the root declaration changes by -13 bytes. Applying that delta to the capture yields an estimated 227263 bytes and 14 files, below the unchanged 262144-byte, 32-file limits. This is an estimate based on the previous capture, not a fresh native admission scan. The next native capture is owned by the main task. No heavy Cargo build was run.

Files changed: 🌎️hub/🏗️bootstrap/📨️document-routes/🦀️.rs and its 📦️packages/🦀️rust/Cargo.toml.
