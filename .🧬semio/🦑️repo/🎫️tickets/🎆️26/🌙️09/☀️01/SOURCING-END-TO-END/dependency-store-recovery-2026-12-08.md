# Dependency Store Recovery, December 8, 2026

## What broke

| Time (CET) | Event |
| --- | --- |
| 11:10:05 | `repo cache gc --idle` started. Its run record still says "running", its output is empty and its process is gone. |
| 11:11:20 | Every repo command failed: `No sealed snapshot exists yet and the live tree cannot be promoted: ENOENT … node_modules/typescript`. The front door failed with `SEMIO_INSTALLED_DRIFT`, and the sealed snapshot was withdrawn. |
| 11:14:25 | The dependency image `.cache/b/d/` (`fixed.dmg`, 29 GB) was recreated empty, with a new allocation. Generation `j/895d950eb0a479e27a96` was gone, and 1,079 of 1,213 root `node_modules` links dangled. |
| ~11:15 | Sourcing launch `cuto-1` failed: `missing @bytecodealliance/preview2-shim browser shims`. |

Every agent on this machine was blocked. Root-cause analysis is delegated, and the findings will go in [dependency-store-wipe.md](dependency-store-wipe.md).

## Recovery

1. [restore-dependency-generation.sh](restore-dependency-generation.sh) rebuilt the lost generation in place: it copies `package.json`, `bun.lock`, `bunfig.toml`, the workspace manifests and the patches, then runs the pinned Bun 1.4.2 with `install --frozen-lockfile` (1,327 packages, 41 s). Afterwards no link dangled. The repo could not repair itself, because its front door statically needs installed packages.
2. `repo dependencies ensure` then refused: launcher 1.0.0 was older than the 1.1.0 this checkout needs. The repo's installer would not replace `~/.local/bin/repo` either, because the 1.0.0 build lacks the `, seed, runtime ` marker its replacement check requires. I built 1.1.0 into the ticket's generated folder with the repo's own installer script and swapped it in by an atomic rename, so no other command saw a missing `repo`.
3. `repo dependencies ensure` (22 min) adopted fleet generations for all six scopes (`.`, `♻️mit-bestand`, `✏️s`, `🌎️hub`, `🎓️teaching`, `🏢️semio-tech`), published them as epoch 1, and installed the Python workspace environment.

## Framework gaps found

- **No self-heal path:** the front door's static closure includes installed packages, for example `typescript` through `jco-module-rewrites`. When the store is lost, `repo dependencies ensure` cannot start, which is exactly when it is needed.
- **Launcher replacement:** the installer refuses to replace a launcher it built itself before the seed marker existed. Recovery needed a manual atomic swap.
- **Ensure cost:** the ownership walk ran 1.8 M `readText` steps (about 1,600/s) and was most of the 22 minutes.
