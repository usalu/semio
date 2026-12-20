# Micromamba 2.10.0-0 macOS asset no longer matches the repo pin

**Found while joining a new fleet machine (`g1-m21`, macOS arm64) on 2026-12-19. No pin was changed.**

## Symptom

`repo tools setup all` stops at the `python` native stage:

```
Digest mismatch for https://github.com/mamba-org/micromamba-releases/releases/download/2.10.0-0/micromamba-osx-arm64:
expected sha256 c547639f5caf742236641c362746abb4a3505774753ecd08fe341643670c4c01 (15635200 bytes),
got      ac64879196cd2dac613001da3ca6692d50a2ae1610abea22de054de24dae6476 (15635200 bytes)
```

The pin lives in `🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📦️packages/🐍️python/🧱️native/🔣️.json`.

## Evidence (GitHub public release API, read-only)

- Release `2.10.0-0` was published 2026-10-26, author `github-actions[bot]`, `immutable: false`.
- All 36 assets (every platform, binaries and `.sha256` files) were created and updated in one 3-second window, 2026-12-18 22:27:38 to 22:27:41 UTC, uploaded by `github-actions[bot]`: a whole-release re-publish, not a single swapped file.
- GitHub's recorded digest for `micromamba-osx-arm64` and the release's own `micromamba-osx-arm64.sha256` both equal the hash the download produced (`ac648791…6476`). The download was therefore not corrupted in transit.
- The size is identical (15,635,200 bytes); the content differs.

## What is not known

Whether the re-publish is a benign rebuild (re-sign or CI re-run) or an upstream compromise. The release is mutable, so the pinned bytes can change under a stable tag.

## Decision taken on g1-m21

Held: the pin was left alone. Updating it would replicate to every fleet machine and change the trusted binary fleet-wide. Other machines have the old binary verified in their caches (see the `blockers` records of `g1-m13` and `g1-m02`).

## Suggested next steps for the pin owner

1. Ask the micromamba maintainers why release 2.10.0-0 was re-published on 2026-12-18, or compare against a signed or reproducible build or the conda-forge package of the same version.
2. If benign, update the pin for all platforms of this release together.
3. Consider pinning a content-addressed mirror, because a mutable GitHub release can change bytes under a fixed tag.

## Update: independent cross-check (g1-m21, 2026-12-19)

The conda-forge package `micromamba-2.10.0-0.tar.bz2` (osx-arm64, uploaded 2026-10-26, sha256 `acef4eaa…caa6`) contains `bin/micromamba` with sha256 `c547639f…c4c01`, exactly the repo pin. The GitHub asset re-uploaded on 2026-12-18 (`ac648791…6476`) is the outlier. **Do not bump the pin.** The pin is correct; the GitHub release asset changed.

Workaround used on g1-m21 (local, git-ignored): the conda-forge binary, verified equal to the pin, was copied to `.cache/b/t/m/native/micromamba/2.10.0/darwin-arm64-c547639f5caf7422/micromamba`, where the downloader accepts it without downloading. Other machines without the cached binary hit the same failure; the durable fix is to point the pin's source at conda-forge or a content-addressed mirror instead of the mutable GitHub release.
