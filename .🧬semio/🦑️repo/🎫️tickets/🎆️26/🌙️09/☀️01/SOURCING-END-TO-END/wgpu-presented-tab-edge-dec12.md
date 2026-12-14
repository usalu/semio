# WGPU presented tab edge

The retained scene caller requires a node’s position at the accepted content focus order boundary. Added an explicit-node query to the existing FocusState tab-order collector and a Ui query that uses the presented tree and router only, refusing absent, closing, unpresented, and removed owners. It never changes actual focus. The caller first validates the scene’s window generation, retained node key, document and host identity. A node outside the focus order returns false; forward means last and backward first.

Added engine regression for first/last in both directions, missing window, no presentation and removed node. Four direction/edge cases live in a neutral JSON fixture, checked independently by Bun. Rust regression and scoped compilation were not run here; the coordinator owns the Wasm check.
