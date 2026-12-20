# CLI owner alias pre-release review

Read-only review of the live shared source while install `20261220T070337525Z-90054-v8h4ki` awaited capture. No compiler, support process, or additional Cargo invocation was started; this does not establish the install's eventual captured identity.

`⌨️cli/🧭️repo-cli/🦀️.rs:60,134,173,175,192,203,210` now names the compiler-ingress, mesh, land-status, land-stage, rust-change and leases owners with public crate reexports and test-rust with a private crate alias. This matches the visibility of the preceding module declarations. Their original entry functions are public: `try_run` for ingress, land, rust-change, leases and test-rust, and `ensure` for mesh. The native binary's direct ingress and mesh calls still refer to the public aliases.

The CLI manifest declares all seven direct package dependencies. A bounded lexical check of their root Rust sources and the mesh test module found every referenced `semio_framework_*` path in the corresponding normal or dev dependency tables (`20261220T070601894Z-92285-rdqema`). Ingress's Unix, Linux and macOS branches use its local functions and standard-library FFI; mesh's Unix and Windows child setup uses platform-gated standard-library extensions (`20261220T070614107Z-92608-ikdbhi`). No definite missing direct dependency or visibility blocker was found in those inspected branches.

This is not a Rust typecheck, an exhaustive macro or generated-code dependency analysis, or a runtime test. The owner's separate locked offline metadata result establishes its own resolution scope only. The captured native build, real generated source admission, unit tests and Windows/Linux execution remain necessary proof.
