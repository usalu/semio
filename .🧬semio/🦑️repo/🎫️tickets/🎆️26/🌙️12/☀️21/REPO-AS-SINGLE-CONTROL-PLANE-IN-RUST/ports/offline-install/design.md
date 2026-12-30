# Download-free new generation after a lock change (design, not built)

## Numbers (23 Dec, this Mac)
| | value |
|---|---|
| Disk floor (hard watermark) | 13824 MiB |
| Free when measured | 18977 MiB, so 5.0 GiB of headroom |
| Full size of one generation | 1.4–1.7 GB |
| Private bytes of a generation Bun cloned from its cache | 0.34–0.37 GB |
| Six scopes at full size | 8.4–10.2 GB, does not fit |
| Six scopes as clones | 2.0–2.2 GB, fits |
| Time, root scope, last install with downloads | 181 s |
| Time of an offline clone install | not measured |

## Cache completeness (`cache-completeness.py`, read only; list in `completeness-2026-12-23.txt`)
It walks each lock from its workspaces, skips packages for other platforms with everything only they reach, and compares name and version with the manifests in `.cache/b/d/m/bun-cache`.
- root `bun.lock`: complete.
- the five other scope locks: 29 registry packages missing, among them `@typescript-eslint/*@8.72.0` (10), `esbuild` and `@esbuild/darwin-arm64` 0.28.2, `@types/bun` and `bun-types` 1.4.4, `brepjs`, `brepjs-opencascade`, `manifold-3d`, `postcss@8.5.31`, `undici@7.30.1`.
- the build tools lock: 25 missing.
- 297 lock rows are not registry packages (workspaces) and are not checked.
The `✏️s` generation holds `@types/bun@1.4.4` although the cache does not. Why the cache lost or never had these is not established. So a download-free start is possible today for the root scope only.

## What it needs
1. **Enforced offline.** An install mode that cannot download: Bun runs with its registry pointed at a closed local address and proxies unset, so a cache miss fails at once. A test with an incomplete cache must see the failure and zero connections on a local listener. `SEMIO_REPO_DOWNLOADS=off` alone only refuses at the command level.
2. **Completeness before the start.** The producer runs the walk above on each scope's staged lock and refuses that scope before staging, naming the missing packages (en, de). Integrity is Bun's to check; a present directory with a matching manifest is what this check proves.
3. **Admission by private bytes.** When the cache and the stage are on one volume that clones (APFS, ReFS, Btrfs, XFS with reflink), a scope asks for its expected private bytes: the last measured private bytes of the scope, else 0.4 GB, plus a margin. Where cloning is unavailable it asks the full size, as today. After each scope the private bytes are measured and recorded, and admission of the next uses the measured free space, so a wrong estimate costs one scope, not the floor.
4. **Removal-only locks** then need nothing further: every tarball of the new lock was one of the old lock's, provided the cache is complete for it.

## Open
Measure one offline clone install of one scope (time, private bytes) once the disk and the pause allow it.
