# Gateway Cargo Manifest Duplicates

The managed gateway reached native staging after the scheduler repair, then returned status 1 before Cargo compiled any package. The manifest parser reported a duplicate `semio-framework-repo-cli-serve-command` dependency. The repo CLI manifest contained eight duplicates in `[dependencies]`: graph reset, fleet command, session command, mesh ensure, test Rust command, leases command, serve command, and resident client. Both copies of each key declared the same path. I removed the repeated records and retained each dependency.

Python's TOML parser verified the updated dependency table in managed run `20261220T101148846Z-92249-i83g0b`. A wider read-only audit parsed 5,592 framework, hub, and plugin Cargo manifests with zero errors in `20261220T101214145Z-92633-gb79yr`. I retired the failed native-only probe and started managed retry `20261220T101214152Z-92634-nkaco4`.

The managed dependency preflight also found zero missing or invalid manifests across 567 production path dependencies of the actual Semio MCP target in `20261220T101409508Z-95265-is8azd`.
