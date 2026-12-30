# Renderer boot manifest recovery

The managed tool setup reached native storage preparation, then exited with reference `83478929` because `dev/🖥️renderer/🔣️entries.json` was absent. The Vite renderer selector and distribution linkage import this authored manifest. The builder derives its renderer root from the `dev` directory. Both boot modules are present under `dev/🖥️renderer`.

The manifest now maps React and WGPU to their respective boot adapters, relative to the renderer root. The existing independent Vite fixtures verify both choices resolve exclusively to the requested adapter. The two suites passed four tests and 21 assertions under receipt `20261226T212205421Z-96610-8wcok2`.

The replacement managed setup run is `20261226T212209171Z-97738-xhxmk1`. Its publication of the missing Rust partition image still needs verification.
