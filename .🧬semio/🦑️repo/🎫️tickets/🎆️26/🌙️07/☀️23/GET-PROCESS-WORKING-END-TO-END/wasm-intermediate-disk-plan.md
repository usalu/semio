# WASI Intermediate Disk Plan

Read-only metadata inventory after cut8 publication, scoped to `🗑️generated/native/build/wasm32-wasip2/wasm-prototype/build`. It excludes the separate raw `native/target`, its `.d` and build-start receipt, source snapshot, modwork and installed bundles. No deletion was performed. At inspection 256 unit directories of at least 10 MB had every regular file older than Dec 2 08:43 local, link count one, no symlinks, and a later same-crate sibling with the same library fingerprint filename modified after that time. Their sum was 7,539,362,314 logical bytes (~7.02 GiB), not a filesystem-free-space guarantee; this bound cannot yield 8 GiB. Modification times do not establish which cut produced a unit, and same target name does not establish feature or dependency equivalence. Treat these as potential recomputable intermediates, not verified cut6-only duplicates or current-unit-safe removals.

Eight largest non-component example units below had no open handles in a scoped `lsof +D` at inspection; recheck every selected directory and its files immediately before any operation, confirm the WASI compiler is terminal and that later siblings are not in use by another build. Their logical total is approximately 0.82 GiB. Paths relative to the build directory above:

| Unit | Bytes | Latest file local Dec 1 | Later same-target sibling |
| --- | ---: | --- | --- |
| `semio-plugin-actor-input-decoder/f016839894969f2c` | 110,307,348 | 07:09:16 | `9603d00b4d1689b1` |
| `semio-plugin-actor-input-decoder/746ad06939a48289` | 110,272,150 | 13:51:23 | `9603d00b4d1689b1` |
| `semio-plugin-actor-input-decoder/1569d2c31953b5f4` | 110,229,569 | 12:24:49 | `9603d00b4d1689b1` |
| `semio-plugin-actor-input-decoder/4be307c128617027` | 110,197,424 | 11:17:39 | `9603d00b4d1689b1` |
| `semio-plugin-actor-input-wire/5e82d2da5479d7b4` | 109,722,278 | 07:08:05 | `75b84f6e1bbbcbab` |
| `semio-plugin-actor-input-wire/1d769ec6f25b2037` | 109,682,318 | 13:49:35 | `75b84f6e1bbbcbab` |
| `semio-plugin-actor-input-wire/6fedf56a4c05f550` | 109,646,266 | 12:23:23 | `75b84f6e1bbbcbab` |
| `semio-plugin-actor-input-wire/323a15b5d08dbf7e` | 109,608,682 | 11:19:03 | `75b84f6e1bbbcbab` |

A newer hash can represent a different feature/profile/dependency graph. Removing older units risks future recompilation and can invalidate links into an old Cargo graph; do not touch the target outputs or reuse a still-running graph. The 256-unit aggregate was not individually checked for open handles or exact contents, so it is an upper-bound inventory, not a bulk deletion list.
