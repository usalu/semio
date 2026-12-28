# Renderer source registry repair

The Vite renderer selector and the repository's playground release inference both imported a renderer-entry JSON file that was absent from the live tree. The missing import blocked consistent source capture for the focused repository tests.

The restored registry points to the existing React and WGPU boot adapters. The development renderer already has a portable fixture specifying those paths and the default selection. A direct production check ran that fixture with Ajv, confirmed that each file exists, and verified that playground release inference observes the expected React runtime source. The full Vite release and repository snapshots are still in progress.
