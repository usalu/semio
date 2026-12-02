# Native FEM Bridge Verification

The bridge exposes `list-mutations` only; no read or transform operation exists in its command router.

The repository compiler ingress rejected a direct Cargo invocation because it requires the repository launcher and enforcing store. With the authorized native fallback, the current bridge is building offline and locked with three jobs. Its artifact lane is `J:\t\codex-native2d`, its build lane is `J:\t\codex-native2db`, incremental compilation is disabled, and temporary files use `J:\t`. The Cargo configuration overrides rustc with `rustc` and clears the wrapper. The lanes were coordinated with the native FEM test agent.

The current standalone bridge built successfully with `cargo --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' build --offline --locked --manifest-path '✏️s/🔌️plugins/🏗️fem/🏭️bridge/Cargo.toml' -j 3` in the environment above. Executable SHA-256: `7e441a2c7dff01f39a54fffeF78608a7bd4cc664a59024403126102e654ffb06`.

`list-mutations s.fem.2d 1 any` and `list-mutations s.fem.3d 1 any` each returned valid `semio.repository-test.runtime-inventory/v2` JSON with 39 unique IDs. The 2D inventory contains region verbs while 3D contains solid verbs. The 2D results transient surface returned `set-playback-clock`. A `read s.fem.2d 1 any` invocation exits 2 as unsupported, consistent with the source; the bridge does not expose a transform operation either. The build lane was released after verification.
