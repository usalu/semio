# Surface Paint missing owner declarations

The two missing Paint document and stroke package paths were declared only in Paint Cargo.toml and SURFACE_PACKAGES; no Rust source imports either crate. Existing model, gesture, and raster-host owners remain the active implementations. The captured older Paint manifest also did not declare those split crates. No workspace Cargo.lock contains either crate name. Peer listings on g1-m02 and g1-m11 showed both paths absent.

Removed only the two unused dependency declarations, the duplicated document testkit edge, and their surface test route entries; no Paint implementation or features were removed. Added a language-neutral owner fixture and registered a test in the existing surface source suite. It first failed on the missing owner and then passed in run 20261227T042659592Z-18598-lt1pbx (1 test, 22 assertions), cross-checking the manifest with @iarna/toml. No heavy build ran.
