# Generated Inode Reclamation Follow-up

Read-only census. The earlier `current-native-2d-final` and `law-preparation-layout-caps` candidates are already absent. No deletion was performed. Counts are directory entries below each path and can change. This sandbox exposes an isolated process namespace, so no host-wide active owner or open-file absence is established: verify those on the host immediately before removing any candidate.

Four old independent Zig caches are possible candidates:

| Relative to ticket generated directory | Entries | Last contained file mtime | Evidence |
| --- | ---: | --- | --- |
| `lguest-zig` | 1,026 | Nov 29 04:18 | Old `lguest-build.sh` used this separate cache. |
| `guest-native-zig` | 1,026 | Nov 25 22:42 | No exact ticket script reference found. |
| `ui-history-mounted/zig` | 1,026 | Nov 25 21:18 | Sibling mounted history test binaries and rlibs remain outside this subtree. |
| `law-projection/zig` | 1,026 | Nov 25 22:02 | Sibling paged-list law binary, rlibs and probe remain outside this subtree. |

Each contains 57 directories, 968 regular files and one internal relative symlink; no shared hardlink was found in the two guest cache candidates. Remove symlinks as links and never follow them. `git ls-files` reports no tracked entries in either guest cache. The old guest build used the component workspace whose actual lockfile is `🌎️hub/Cargo.lock`, outside all four candidates. The active `check-current-wasip2.py` explicitly names `guest-zig`, `guest-zig-local` and `builder/lane-wasip2`, not the old guest cache candidates. Preserve the active lane and its component under `builder/lane-wasip2/t/wasm32-wasip2/prototype`, plus `guest-browser-current` verification artifacts.

`current-native-json` contains 106 rlibs and 107 metadata artifacts, so it remains protected pending exact-graph assessment. `m` contains storage-image metadata. `bindgen-memory/build` contains 2,782 entries but is referenced by the binding workflow and was not classified safe. The live `zig`, `zig-local`, `guest-zig` and browser/WASIp2 lanes remain protected. These are candidate paths and counts, not a host-process clearance or a recommendation to discard retained evidence.
