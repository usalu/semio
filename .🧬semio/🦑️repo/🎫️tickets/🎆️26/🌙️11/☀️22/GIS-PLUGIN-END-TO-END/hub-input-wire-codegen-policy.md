# Hub Input Wire Codegen Policy

The signed Hub release build waited on an estimated 5890 MiB for `semio_plugin_actor_input_wire` under `release+lto-off+cgu-1`. Three matching recorded peaks were 5,226,828,432, 5,258,810,024, and 5,256,581,872 bytes. The release Hub profile policy now assigns this package eight codegen units, matching neighboring managed Hub overrides. Release mode, opt-level 3, LTO setting, signed session, and acceptance stage selection remain authored as before.

A language-neutral cross-platform fixture covers native release for Darwin, Linux, and Windows and excludes other owner, profile, target, and producer cases. The focused test compares Bun and third-party TOML parsing, validates the policy plan, and checks rejection of a tampered setting. Red run `20261213T131639275Z-47412-h3g8tg` expected 8 and received no override. Green full profile run `20261213T131828271Z-48699-jye9uw` passed 24 tests and 1159 assertions. The existing Hub expected list and Rust neutral profile fixture were updated.

Expected compiler telemetry key: `semio-plugin-actor-input-wire@semio_plugin_actor_input_wire|host|release+lto-off+cgu-8|lib`. No compile has measured this key; reduced peak is a hypothesis, not a result.

`supervisor.mjs --retained-hub` without a digest passes `--source-cut`; the Hub owner captures a fresh checkout snapshot and returns its retained session digest to the shell. The signed acceptance sequence remains shell-first, shell-archives, shell-index. A fresh cut alone does not establish that the running sealed profile renderer has the new schema: after normal implementation promotion, verify the emitted package selector and receipt. No Hub compilation, restart, or manual implementation promotion was performed.
