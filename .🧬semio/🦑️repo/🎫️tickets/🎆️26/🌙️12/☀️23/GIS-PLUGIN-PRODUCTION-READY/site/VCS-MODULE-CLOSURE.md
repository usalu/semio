# GIS VCS explicit source paths

`semio-hub-gis` depends normally on `semio-plugin`, which depends normally on `semio-plugin-time-travel`, which depends normally on `semio-os-vcs`. The VCS root mounts `🚪️io` and its `💾️binary` and `📝️text` children as inline modules with explicit directory paths; the descendant `#[path]` values resolve below those directories, not directly below the crate root. All five nested references exist with exact spelling.

A read-only check traversed 33 files in the explicit production module closure, including the normal history-page-stack and entity-identity package roots, and found no missing named modules (run `20261228T130457406Z-61350-xeyid6`). Test-only references were excluded; the check does not prove compilation or other dependency closures. No build was started.
