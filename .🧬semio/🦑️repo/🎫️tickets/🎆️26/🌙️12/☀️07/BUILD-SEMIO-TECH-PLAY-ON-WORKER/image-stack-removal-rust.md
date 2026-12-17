# Image stack removal, Rust half

Paths below are relative to `🧰️framework`. `R` = `🛍️products/🦑️repo/🔨️modules/📚️library`, `P` = `🔨️modules/🏃️process`, `NB` = `P/📦️artifacts/🏗️native-build/💾️storage`. No cargo build was run; consistency was checked by inspection and grep (no `hdiutil|diskutil|diskimages|.dmg|.asif|sparseimage` remains in any `*.rs` or `Cargo.toml` under `🧰️framework`).

## Native binary and fleet entry

- The native `repo` binary comes from crate `semio-framework-repo-cli` (`R/../⌨️cli/📦️packages/🦀️rust/Cargo.toml`, `[[bin]] name = "repo"`, lib `../../🦀️.rs`, bin `../../🚪️entrypoint/🦀️.rs`). Everything Rust below is compiled into it through that crate's path dependencies and `#[path]` modules.
- Fleet entry (`~/Library/Application Support/semio/fleet/entry/`): `boot.sh`, `boot.ps1`, `boot.mjs`, `boot.prev.mjs`, `entry.json` (manifest with sha256 per file), `boot-channel.json` (attempt/backoff state of the boot channel), `native/{repo,repo.digest,gate.json}`, `last-good`, `gate/`, `code/<digest>`.
- Sources: `R/../🤝️shared-worktree/🔁️replica/🥾️entry/{🐚️.sh,🔵️.ps1,🟦️.ts,🟨️.mjs,🦀️.rs}` (`🐚️.sh` is installed as `boot.sh`). The native binary is staged by `🔁️replica/🔄️native/🦀️.rs`: it copies a new binary beside `native/repo`, checks it and renames it over it; `native/repo.digest` holds the digest of the sources it was built from (`embedded_digest()` reads `native-digest.txt` of the release build); `native/build.json` optionally makes the machine build it. `gate.json` is the verification result of the staged binary (sha256 + ok).
- The boot shim is the opener of the images: `🥾️entry/🐚️.sh` function `attach_images` (looks for `.cache/b/*/fixed.dmg`, runs `🤝️shared-worktree/🖼️fixed-images/🟨️.mjs` through the launcher, `repo` or bun before every start). That shim, `🔵️.ps1`, `🟦️.ts`/`🟨️.mjs` copies and the tests `🧪️tests/🍎️launcher-first`, `🧪️tests/🐕️liveness.ts` are not Rust; the parent must remove `attach_images` and the comment line 2, then bump the entry so `entry.json` is rewritten (boot version 45 today). Redeploy = rebuild `semio-framework-repo-cli` in release (new `native-digest`), stage it to `entry/native/repo`, reinstall the entry so `boot.sh` has no `attach_images`.

## Deleted Rust (files, Cargo.toml, crate dirs, Rust tests)

- Crates: `semio-framework-image-detach` (`P/💿️image-detach`), `semio-framework-native-image-attach|grow|shard-growth` (`NB/🍎️image/{🔗️attach,📈️grow,🪜️growth}`), `semio-framework-native-directory-grow` (`NB/📁️directory/📈️grow`), `semio-framework-repo-cache-elastic` (`R/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📐️elastic`), `semio-framework-repo-cargo-image-shards` (`R/🏃️process/🦀️cargo/🛤️native/🖼️image-shards`, whole dir), `semio-framework-repo-cargo-unit-hashes-kick` (`🗑️unit-hashes/👟️kick`).
- Also: `NB/🍎️image/📏️capacity/🦀️.rs`, `🚰️gc-once/🖼️images`, `…/🏪️store/🍎️mounted` (kernel, witness, attachment, receipt, tests), `🏗️build/⌨️command/🦀️cargo/🛤️session/🔌️store` and its fixtures `unmounted-launch.json`, `effective-free.json`, `🧹️cache-gc/📋️status/💽️observe/🍎️macos`, doctor `🔎️probes/💾️storage/*/🦀️.rs` and `💿️disk-arbitration/{🦀️.rs,🧪️tests/🦀️.rs}`, unit-hashes fixtures `kick.json measure.json image-need.json` and `🐍️measure.py`.
- Left in place for the parent (TS, JSON, py): every `🟦️.ts`, `🔣️.json`, `🐍️.py` and `.mjs` in those dirs; the parent deletes `🍎️image`, `💿️image-detach` whole.
- Workspace: 8 members removed from `Cargo.toml`, 1 added (`🈵️out-of-space`); cli `Cargo.toml` lost 7 path deps and gained `semio-framework-repo-cargo-out-of-space`; doctor, agent-sessions, gc-once, unit-hashes `Cargo.toml` lost their image deps.

## New crate `🈵️out-of-space` (`R/🏃️process/🦀️cargo/🛤️native/🈵️out-of-space`)

The part of image-shards the Cargo launcher still needs for a full disk on any backend: `disk_full_text`, `io_disk_full`, `Execution`, `retry_when_full`, `CriticalPorts` + `require_host_above_critical` + `HostCritical` (message en/de), `critical_host_free_bytes`. Schema `🧬️schema/🔣️.json` (Relief critical bytes 8 GiB, `outOfSpaceRetries` 1), fixtures `critical`, `retries`, `diskTexts` copied from the old corpus, tests agree with the `regex` crate. Dropped: lane growth (`require_lane_growth`/`retry_lane_growth` were already dead: verdict was the constant `"capped"`), snapshot prune of the backing, `partition_of`.

## Edited Rust

- Session `🛤️session/🦀️.rs`: no store gate, `Launch::begin(root, cargo, compile)`, no lane image `prepare`; `🪝️hooks/🦀️.rs` uses the new crate, `free_bytes` is the volume under the cache root (no `effective_free`), `attempt` has no `remaining`, `release(false)`.
- `🛤️lanes/🦀️.rs`: `acquire_pooled_lane_prepared` merged into `acquire_pooled_lane` (no `prepare`).
- unit-hashes: `🖥️host` is df only (`parse_df`, `measure`, `bounded_runner`); `📏️measure` is just `Facts{volume_bytes,free_bytes}`; `♻️reclaim` has no `Image`/kick; `🎟️lease` has no `image`, `measure_full` = df capped by the capacity, `host_free_bytes: None`; `🌊️watch::Sense` has no `image_need_bytes`; `Request.flow` became `Request.request: bool` (no `--image`/`--mount`); schema lost `kick`, `measure`, host `info*`/`*Key`, `ReclaimKick`, `MeasureVectors`, `kickIneffective`, `LeaseRequest.image`, `approachImageFreeBytes`; `HostVectors` is `{df, measure}`; fixtures `cli.json`, `reclaim.json`, `host.json` and oracle `🐍️host.py` adapted; tests drop 9 kick/shard/partition tests.
- cache-gc: `📋️status/💽️observe` has no mounted-volume branch, `🎬️tasks` no `retired-mounted-image`, fixture `apfs-volume.json` deleted, command passes no image to `reclaim::serve`.
- store custody: `GraphStoreBackend` and `Platform` have only `Directory`.
- budget reader: `usable_bytes = filesystem_bytes`; fixture `budget-reader.json` usableBytes equal to filesystemBytes.
- sandbox reclaim: no detach (`reclaim(root, home, time, env)`).
- doctor: no `DiskImages`/`Hdiutil`, no `disk-arbitration` probe (probe `host` keeps event daemons and change rate), no repairs `host-leaked-images|storage-images|storage-grow`, no `--grow` (README adapted), partitions are `directory|absent`.
- gc-once: no image retirement, `Done.images` and `"images"` of `applied=` removed.
- workspace-cleanup: protection is `fixed.dir` only; fixtures `fixed.dmg` renamed `fixed.dir`.

## Parent follow-ups (TS twins and shared data)

1. TS `usableBytes` must be `filesystemBytes` (`budget/🟦️.ts` still calls `nativeImageUsableBytesV1`).
2. unit-hashes policy schema is shared: the TS twins `⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/{🦀️native,♻️auto-reclaim,🏦️headroom/🎟️lease}`, `🏗️build/🧹️cache-gc/🧮️sweep` and the schema-document-index must drop `kick`, `measure`, host `info*`, `LeaseRequest.image`, `approachImageFreeBytes`, `kickIneffective`, `--image/--mount`; reclaim prose still says "image" and keeps the claim names `rust-image-reclaim*`.
3. Budget policy still carries `$defs.imageCap` and `imageShards.enabled`, read by the Rust budget reader (`project()`).
4. `UnavailableCheck::{ImageReceiptShape,ImageSweepStampAbsent,ImageSweepStampStale}` and the store `GraphStoreLeaseKeys::for_image` naming remain.
5. Doctor analysis (`🧮️analysis/🦀️.rs`), rules, texts (`growRow`), `📄️oracle.json` and the TS `🔌️ports/🟦️.ts` still know image findings (`storage.image-*`, `host.images-many`); with the probes gone they cannot fire. Doctor `🔎️probes/💾️storage/{🕸️retirement,📜️journal}/🧪️tests` and `💿️disk-arbitration/🧪️tests` keep only TS/json/py.
6. workspace-cleanup TS `isNativeImagePath` and `nativeBacking` constant (fixtures now `["fixed.dir"]`).
7. bazel scopes JSON `R/🏗️build/🔧️tools/🏗️bazel/🎬️scopes/🔣️.json` (~248, 721, 1194, 1667) names `mounted-image` paths; `🏊️pool/🧩️image/🟦️.ts` names `image-shards`; schema-document-index `library.json` and `task-plan-real.json` name the deleted crates.
8. Elastic TS/json/py left in `📐️elastic`; `directory/📈️grow` and `🍎️image/*` TS left for deletion.
