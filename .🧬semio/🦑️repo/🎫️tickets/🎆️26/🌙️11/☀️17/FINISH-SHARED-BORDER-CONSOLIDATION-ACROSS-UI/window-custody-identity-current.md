# Window custody identity

Window witnesses and session revocation now use plugin ID, instance ID and app ID together. Removing or replacing one program leaves witnesses for another program with the same numeric instance live; explicit topology-wide and window-wide revocation retain their former behavior. Operation custody validates the full program before accepting a window, and picker ownership checks the same identity.

A standalone std-only rustc test passed both window laws. Three shared-receiver cases and three lifecycle cases matched their language-agnostic JSON fixtures and an independent SQLite query. The changed Rust files passed syntax parsing. The integrated WGPU crate was not typechecked or run in this pass.

Separate observation: OperationCustody keys activations by numeric instance and refuses a concurrent collision before window binding.
