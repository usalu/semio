# DWG viewer and export packages

Restored Cargo declarations for the AC1024 viewer and editor export implementations, and the viewer crate entry that assembles its existing modules. Direct and development dependencies follow source imports.

Verification: smol-toml parsed both manifests and the DWG lockfile; each package dependency set exactly matches its lock entry, and every explicit path and library entry exists. `cargo metadata --locked --no-deps` succeeds for the DWG workspace. Full locked metadata was cancelled after waiting over one minute for repository capacity; dependency resolution remains unverified.
