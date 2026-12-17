# Playback Integration Audit

- Both results config projections compose durable `playback` with an optional window-local clock (`◻️2d/.../📊️results/🎚️config/🦀️.rs:239`; `🧊️3d/.../📊️results/🎚️config/🦀️.rs:233`). The panels and play-app adapters call these projections. The public `ResultDisplay` contains display selection only; both current constructors supply its three fields.
- The 3D editor unit test at `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs:202` still constructs `source_id: Some("dead".into())`, unlike the encoded source identity used by the adjacent 2D test and 3D command tests. Update the fixture if that test dispatches or validates the command.
- The 3D window config exposes the 2D results-state crate’s `FemPlaybackClock` in its public `effective` signature (`🧊️3d/.../📊️results/🎚️config/🦀️.rs:233`). Move the clock to shared FEM app-surface or a shared results-state interface to avoid coupling 3D public API to a 2D implementation.

This is a static inspection only; no build or mount was run, so compile and runtime behavior remain unverified.
