# Shared Root Contract Boundary

The registered native run 20261220T210203397Z-39882-7zxu2r failed because snapshot projection imported SharedRootCursor and SharedTypedRoot from its retained-clone dependency, while that contract did not declare its authored shared-root module. The cursor and trait already live under retained-clone/contract/🔗️shared-root and projection already has the contract dependency.

The contract now declares and exports the existing owner module. This introduces no compatibility alias or new dependency. Inspection run 20261220T211912480Z-60906-41rdpf compared the cursor implementation against the current clone cursor trait. Existing snapshot-projection shared_root integration tests and their neutral fixture exercise deep publication, shared typed access and cancellation.

The compiler and these integration tests have not been rerun in this task: the parent is managing the native retry alongside the active browser build. A fresh registered native run is required to verify the cursor itself and downstream consumers.
