# Vite Temporary Dependency Binding

The retained React launch failed because `🧰️framework/node_modules/.vite-temp` is an ordinary empty generated directory, not a workspace package link. The nested dependency scan classified its real path as workspace source, while the captured source excludes `node_modules`.

The generated dependency cache schema now names `.vite` and `.vite-temp` exactly. Overlay binding, bounded path preflight, and captured workspace binding verification all use the same list. Other names and workspace link verification remain unchanged.

The language-independent JSON fixture covers both cache names and similarly named non-cache entries. A SQLite oracle checks the expected names independently. Before the fix, the focused test failed because `.vite-temp` was present in the bound overlay. After the fix, `repo test-file` passed all 9 tests, including root and nested caches and rejection of an escaping workspace package link. An existing overlong-path test assertion was updated to check the actual stable error identifier and detail.
