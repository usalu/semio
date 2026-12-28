# Block 3D subset inference dependency

The release reported E0433 for both `schema::inferences` uses in the Block 3D subset. The separately owned `semio-s-artifact-block-3d-inferences` crate already appears in the facade manifest and publicly defines the requested inference type and descriptor. The subset now references that actual dependency directly; its schema descriptor continues to use the schema crate. No dependency or lock change was needed.

The language-neutral fixture `🧪️block3d-inference.json` and focused check `🧪️block3d-inference.ts` validate both selected names and the manifest edge using the third-party TOML parser. Equivalent direct check passed in managed light receipt `20261227T130546682Z-12546-eake7y`; this is a source contract check, not a Rust typecheck. The active release will perform the native compile.
