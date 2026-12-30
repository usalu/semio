# a047 release terminal failure

Owner 20261229T152724110Z-99444-gwu9co failed release-27-lean with three E0425 errors at instance docs envelope staging replay-ingress.rs lines 122, 146 and 148: semio_plugin_ownership::granted_effect absent at crate root. Rustc suggests bounded_ownership::granted_effect. Its envelope manifest depends on plugin/ownership/owner and belongs to the root workspace. This is the only distinct rustc error found in the log; repeated terminal tails reproduce the same three sites.

A separate semio_plugin_actor_input_decoder unit was NOT RUN due to compiler-admission tempfail after the parent memory wait; it is not a Rust error. Mixed real diagnostic and tempfail do not meet the tempfail-only retry condition.

Frozen a047 replay-ingress SHA 7d5aed5918f9f0a4edff94e5e192892e24b560ae0895e5b2201da8cc2f269696 has three root calls. Live file at 16:13 hashes 4d3329237a9c3de75ac01f8290d5ddb12e283764dd5303738d7c083fe337507f and has three nested calls and no root calls. This is source evidence, not a successful compile. The manifest is unchanged.

The component-pass driver explicitly applies CARGO_BUILD_JOBS to local jobserver tokens and its preferred count; remote light slots may increase total Cargo jobs and a single compiler may still need growth. Warm retries and sealed job receipts exist, but no public browser-describe selector was found for reusing a finished emitter across a different source cut; the internal retained emitter validates exact source root. No build or source edit was made.
