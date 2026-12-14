# Native 0025 Layout facade direct imports

The actual prototype terminal diagnostics for semio-s-artifact-layout-layout contain five distinct unresolved external crate imports: semio_framework_job, semio_framework_value, semio_framework_value_native_owned, semio_plugin_guest_contract and semio_plugin_runtime_ops_document. All five are absent from the live facade dependencies at ✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/📦️packages/🦀️rust/Cargo.toml. The Layout workspace already declares the first three under their hyphenated package names, so the facade may directly inherit each with workspace = true.

The two remaining exact existing first-party package paths relative to that facade manifest are:
- semio-plugin-guest-contract: ../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️guest-contract/📦️packages/🦀️rust
- semio-plugin-runtime-ops-document: ../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/📄️document/📦️packages/🦀️rust

The terminal error codes also include E0428 duplicate advance_current, independently owned by native_lock_authority. Fixing imports does not establish that the remaining cascade or source errors compile. This was read-only manifest/source inspection; root owns the facade manifest edit and the other agent owns original-body. No build was run.
