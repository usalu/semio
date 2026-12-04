# Hub Map Editor Release Codegen Policy

The coordinator reported the third managed release attempt terminated on the native semio-hub-gis-gismap-editor library with one codegen unit. Its Cargo manifest confirms that exact package name. Added only this package to the existing Hub-owned native release codegen policy at eight units. The policy leaves opt-level 3, ThinLTO, the global one-unit setting, the TXT override and the distinct MCP owner unchanged. Terrain has no package-specific override. The policy digest changes and can invalidate prior managed cache identities.

The language-neutral release-codegen corpus now names Map Editor. Its profile test checks the exact TXT and Map package table, selected macOS/Windows/Linux cases, owner, isolated, prototype, Wasm and descriptor negatives, the unchanged release profile and rejection of a tampered Map setting. Bun TOML and @iarna/toml independently agree on the rendered values. The test failed first on the missing Map selector, then the light profile suite passed 19 tests and 940 assertions. The test title was clarified after that run; the assertions were unchanged.

No native build was started by this change. Actual Cargo unit consumption, rustc flags, memory peak, release output and signed host behavior require the next trusted managed run. The override is not proof of a lower peak or identical executable bytes.
