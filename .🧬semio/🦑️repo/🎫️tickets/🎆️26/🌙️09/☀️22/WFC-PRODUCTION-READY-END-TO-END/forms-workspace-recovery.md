# Forms standalone workspace recovery

The global release model preparation selected `🌎️hub/Cargo.toml` for `semio-hub-forms-component`, which was absent from its reachable packages. The hub's authored repository contribution intentionally excludes `🧩️compositions/📋️forms/**`. The forms root workspace was absent while the component still pointed to hub, and the forms app already pointed to its intended standalone root.

Recovered exact g1-m22 `🌎️hub/🧩️compositions/📋️forms/Cargo.toml` (SHA-256 `a6cb4df6ec0c165f673e1c822bfb9213878b4bf5a95dcbec88f8d15ac8748876`). The existing forms app manifest matched that peer byte for byte. Updated only the component workspace path in `🌎️hub/🧩️compositions/📋️forms/🧩️component/📦️packages/🦀️rust/Cargo.toml` to `../../..`; the result matches the peer exactly. Hub exclusion and the standalone workspace remain intact.

The real repo `cargoWorkspaceForManifest` and `cargoDeclaredPackageSelectionsV1` select the forms root and uniquely resolve the component, run `20261227T055622791Z-11432-yx4v2l`. This is a source-selection check, not a Cargo compile or full release rerun.
