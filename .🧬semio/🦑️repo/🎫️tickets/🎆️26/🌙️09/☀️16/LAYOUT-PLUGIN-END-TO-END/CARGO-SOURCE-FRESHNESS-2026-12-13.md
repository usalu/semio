# Cargo Source Freshness

Offline isolated package; same-length source edit with original nanosecond mtime restored. Held config enables checksum freshness; the command cwd is outside that held root and has a local override disabling it. Each mode uses a separate target. Cross-origin modes share one target between same-named workspaces A and B, with same-length, same-mtime but different sources; cross-root runs from each workspace and cross-outside runs from outside both.

Modes: discovered = no explicit held config; explicit = --config held/.cargo/config.toml; flag = -Z checksum-freshness.

Observed artifact rows:

- No compiler-artifact rows were obtained.

Incomplete: Command '['repo', 'tools', 'exec', '--cwd=/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/🗑️generated/cargo-source-freshness-68349/workspace-a', '--light', 'cargo', '--', '--config', '/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/🗑️generated/cargo-source-freshness-68349/held/.cargo/config.toml', 'build', '--offline', '--manifest-path', '/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/🗑️generated/cargo-source-freshness-68349/workspace-a/Cargo.toml', '--target-dir', '/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/🗑️generated/cargo-source-freshness-68349/target-cross-root', '--message-format=json', '-j', '1']' timed out after 35 seconds

Only the disposable target directories were removed. The generated fixture source and config remain for inspection; no shared lane or config was changed.


The first same-root and second cross-root attempts both reached the managed capacity queue and timed out before Cargo emitted any compiler-artifact row. Therefore the fixture has not verified either freshness behavior yet. The retained script now runs cross-root cases first and records whether binary dep-info contains source root A or B before removing its own targets.

The root investigation separately identified the actual q380849 frame fingerprint as checksum-enabled while its binary dep-info references the still-present retained `443f0c06b8c0` source rather than selected root `f4e4e5151603`; the recorded old file length was 4530 bytes versus 4927 in the selected source. This is separate direct live fingerprint evidence, not a result of the blocked tiny fixture.
