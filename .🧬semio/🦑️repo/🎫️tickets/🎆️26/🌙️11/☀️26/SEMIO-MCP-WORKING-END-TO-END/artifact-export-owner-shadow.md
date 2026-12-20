# Artifact Export Owner Shadow

The real native compiler diagnostic in `cargo-artifacts-EtxGYP.log` reported E0308 at `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🗿️artifact/🦀️.rs:448`: an export metadata tuple shadowed the `&ArtifactJobOwner` argument, so the job settlement received the wrong type. The local tuple is now named `artifact_binding`; metadata selection receives the same tuple, and settlement receives the original session and handle owner.

The existing fixture-driven `artifact_job_handle_is_published_only_with_registered_success` test checks session-scoped handles and denial to a foreign session; `bound_export_metadata_never_leaks_another_owner` exercises the separate binding selection. The changed call and both owner paths were inspected; these tests and the compiler were not run to avoid competing with the active native build. No other production file was changed for this correction.
