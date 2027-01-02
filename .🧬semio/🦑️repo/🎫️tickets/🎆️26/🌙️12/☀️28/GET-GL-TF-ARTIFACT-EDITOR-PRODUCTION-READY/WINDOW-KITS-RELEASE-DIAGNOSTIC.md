# Window kits release diagnostic

The current frozen-cut Cargo log `wCEZFOa/l/cargo-release-00-lean.log:71724` has one distinct hard Rust diagnostic: E0521 in `🪟️window-kits/🎬️media/🦀️.rs:100`, where `ActionFactory::new(&resource.controller_id)` requires the borrowed view to outlive static. The live source at that location now uses fallible `ActionId::try_v1(&resource.controller_id, EXPORT_PLAYBACK_FILE_ACTION_ID)` instead. This is a peer correction after the frozen cut, not proof of a successful current build. No other anchored Rust errors appeared in the inspected log at this observation.
