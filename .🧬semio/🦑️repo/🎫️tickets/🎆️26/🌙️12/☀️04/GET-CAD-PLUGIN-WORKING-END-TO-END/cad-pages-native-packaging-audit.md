# Native CAD Pages packaging audit

The checkout has a managed CAD browser build and a portable static-site packer. The packer’s site registry does not include CAD, so these pieces do not currently provide a zero-touch native Windows or Linux route to the CAD Pages checkout.

## What exists

- The repo graph’s generated-target schema declares `build-{variant}-react-release` under `@semio-tech/framework-os-dev`. The graph fixture names `build-cad-react-release`, and the generated playground catalogue contains `cad`. The distribution build supplies the variant, renderer, profile, and configured catalogue to Vite. Its `SEMIO_STATIC_SITE=1` mode selects hashed flat Vite asset names and enables single-file gzip for copied component cores. The build remains a browser distribution stage. Source owners are `repo/…/🎯️source/🧬️generated/🔣️.json`, `dev/🚚️distribution/📜️script.ts`, `dev/🏗️builder/🌐️vite/🟦️.ts`, and `plugin/🌐️browser-bundle/📦️distribution/🟦️.ts`.
- The OS dev script also registers `static-site <site> <built distribution> <checkout> [--dry-run]`. It uses Bun and Node filesystem and path APIs. It accepts a built directory, splits large files into hashed gzip parts, emits the boot scripts and `semio-site.json`, validates the output, and installs it using a publication journal and `.static-site.json` ownership receipt. The registered site IDs are `forms`, `raster`, `flow`, and `shooting`. The command’s argument guard rejects `cad`. Source owners are `dev/📦️packages/🟦️typescript/📜️script.ts:139` and `dev/🚚️distribution/🌐️static-site/{🏃️execution/🟦️.ts,🎛️sites/🔣️.json,📦️pack/🟦️.ts,🟦️.ts}`.

## Gaps against the current CAD release

| Area | Verified difference |
| --- | --- |
| CAD inputs | The generic publisher requires a CAD site definition before it can pack an existing CAD distribution. The ticket fallback prepares its own session, restores engine artifacts, mounts browser support and staged CAD modules, and sets CAD-specific engine and package omissions in Vite. `production/publish-site.sh` expects the guest and catalogue beforehand. `production/site-release.sh` starts from a finished release guest and prepares its browser module. |
| Browser files | The generic packer emits `semio-site.json`, `semio-parts/*.gzpart`, and its own boot scripts. The ticket assembly adds CAD licences, prunes assets, adapts the launch page and release recovery notice, rewrites URLs under `r/<release>/`, and places `🧾️packed.json` and hashed numbered gzip parts under that release. It runs `check-site.py` before publication. |
| Existing checkout | The local CAD Pages folder has `index.html`, `404.html`, `r/`, and the correct `CNAME`, with no `.static-site.json`. The generic publisher derives replacement authority from that receipt and flags existing unowned paths such as `index.html` as foreign. The fallback instead reads the last pushed release from `origin/HEAD` by default, carries its payload forward for cached entry points, verifies checkout state during staging, and switches `index.html` last through the same shared installer. |
| Native execution | The fallback invokes Bash with process substitution and searches for Unix `bun` through `find -perm`. Its bundle step uses macOS `cp -cR`. `granted.sh` refers to `/Volumes/semio-store`, `vm_stat`, and an absolute user-specific helper path. Guest and engine build companions hard-code `nightly-2026-07-20-aarch64-apple-darwin`. These scripts cannot be assumed to run unchanged on a clean Windows or Linux installation. |

This was a source and checkout inspection. The read-only `repo show project @semio-tech/framework-os-dev --graph-policy=current` query refused because the host is missing its sealed Rust partition. No build, pack, publication, browser run, or download was performed.
