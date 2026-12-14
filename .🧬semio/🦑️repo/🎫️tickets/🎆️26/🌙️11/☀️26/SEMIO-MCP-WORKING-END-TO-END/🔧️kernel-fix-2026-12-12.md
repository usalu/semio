# Kernel compile fix 2026-12-12

Root cause: not a stale-replica revert. The kernel lib was identical to git HEAD. The first-party `FromValue`/`ToValue` derive now requires `#[serde(deny_unknown_fields)]` whenever `#[value(deny_unknown_fields)]` is set. `PluginDocumentTarget` and `HostEffectOrigin` set it only on `#[value]`. The derive errored, emitted no impls, and the `HostEffectOrigin`/`PluginDocumentTarget: FromValue/ToValue` errors followed.

Fix: added `deny_unknown_fields` to the `#[serde(...)]` attribute of both structs in `🧰️framework/🔨️modules/🎠️kernel/🦀️.rs` (lines 121, 134).

Backup: `🗑️generated/kernel-backup/kernel-lib.rs`.
Check: `repo cargo ... check -p semio-framework-kernel --tests` exit 0.
