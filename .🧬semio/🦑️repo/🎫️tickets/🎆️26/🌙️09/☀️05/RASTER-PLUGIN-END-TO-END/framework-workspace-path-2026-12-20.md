# Framework Workspace Member Repair

Two appended workspace members in `🧰️framework/Cargo.toml` included `🧰️framework/` although the workspace root is already that directory. Neither corrected member path has a manifest in the live tree; admission is currently an inline module, and neither proposed carved package is a dependency of any local Cargo manifest or present in the framework lock. Removed only the two dangling membership rows. No source owner or lockfile was changed.

The verified promoted repo ran `cargo metadata --manifest-path 🧰️framework/Cargo.toml --locked --offline --no-deps --format-version 1` successfully (run `20261220T093243488Z-65479-2xckpg`), reporting the correct framework root and 580 workspace members. Full locked offline metadata failed before complete resolution because the local crates.io index lacks `parry3d`, required by framework geometry (run `20261220T093257768Z-65738-wjxrjo`). The no-deps result does not establish full lock freshness; no registry versions were changed and no build was started.

Full online `--locked` metadata subsequently succeeded (run `20261220T093320032Z-66339-z7spw9`), after fetching existing locked registry dependencies. No lock refresh or compiler was run.
