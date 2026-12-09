# Host Temporary Storage Audit

The `semio-repo/501` temporary root contains live host sockets and logs (observed by `lsof`), so the root cannot be retired as a unit. Individual plan directories have not been independently proven inactive.

`semio-mcp-ReJPE3` was absent at inspection. `semio-mcp-MERBWh/s-B46Eix/semio-os-mcp` is a 615,343,424-byte executable dated December 5. No matching process or open descriptor appeared in a point-in-time user-level inspection. The repository temporary-owner contract explicitly preserves unmarked roots and requires proof that owner and all children are dead; this root has no owner marker. Consequently it is not independently safe to collect under that contract.

Witness string tables are process-owned scratch; no witness descriptor appeared in this particular snapshot, but that alone cannot rule out delayed use. Recheck ownership before any separately authorized collection. No files or processes were changed in this audit.

## Native Installation Retirement

The release used installation generation `f0356726b35b26d339295f3b2d33fd2f3ebd17bdcf9a81b3ba643c384006fad5`, whose executable disappeared after installation of `b1e403c0133fd0fba9e795098c58172c18815f306c58b0c15989a43f1b9d8104`. A still-running process had the old executable mapped according to `lsof`; macOS `ps -axo comm=` truncated its path to `/Users/ueli/.loc`. Installer retirement uses that output to protect running executable paths, so the truncation defeats this protection. Promotion and retirement are consistent with the deletion; the actual removing process was not observed.

The macOS implementation now queries libproc for process paths and refuses retirement when process enumeration is incomplete. A targeted test was started through `repo test-rust`; its result is pending. This change protects running executables; an unexecuted path held only by a script is a distinct retention concern. The launcher always sets `SEMIO_TOOL_REPO` to the selected generation, even when `SEMIO_REPO_BINARY` is set separately.

The macOS resolver and enumeration implementation compiled through the registered Rust tool with a 640 MB command grant in `20261209T014609943Z-8833-pmue1x`. A focused macOS executable built from that exact source passed the full current process path test in `20261209T014630067Z-8831-d4puwo`. An independent Python ctypes census on this worker returned 440 paths, recorded five ENOENT results including the already unlinked build launcher, and verified its full current executable path. The full installer package test did not produce an observed verdict. The Cargo wrapper separately preserved the original spawn error across the error and close events in all 12 focused tests in `20261209T013700196Z-93760-gzm9on`.
