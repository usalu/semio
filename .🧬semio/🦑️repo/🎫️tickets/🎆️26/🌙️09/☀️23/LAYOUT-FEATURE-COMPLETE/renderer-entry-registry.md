# Renderer entry registry

The Vite renderer selector imported a missing registry. The existing independent renderer fixtures identify the React and WGPU source entries and the actual files exist. Restored the registry at its imported canonical location with those exact paths.

Focused Bun tests initially failed to resolve the registry. After restoration, both existing suites passed: four tests and 21 assertions. Their checks include Ajv fixture schema validation and Vite resolution of each backend while excluding the other. Run: 20261226T212058270Z-6585-r5ozpp.
