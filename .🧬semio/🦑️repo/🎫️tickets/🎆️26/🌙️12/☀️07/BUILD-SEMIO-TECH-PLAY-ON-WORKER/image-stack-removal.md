# Image stack removal (design step 5)

No disk image is created, attached, measured or grown anywhere in `🧰️framework`. Storage is plain directories through the directory-partition backend; snapshot lanes are clone-based directories.

## Deleted
- TS: `💾️storage/🍎️image` (+ packages mirror, ~146 files), `💾️storage/📁️image`, `🔌️backends/🍎️mounted-image`, `💿️image-detach`, `📁️directory/📈️grow`, `🪪️backing`, tools entries `hdiutil`/`diskutil`, sandbox `🖼️images`/`🧹️image-sweep`/stranded and guarded-detach tests, `🌡️host-capacity/💿️disk-probe`, elastic reservation/curve/largest-fit, leaked-images, `🤫️hot-volume`, checkout-snapshot `💽️volume`, CAS volume gate/compact/physical (CAS volume is now a plain directory), budget `📐️elastic` + `🧩️images` + refresh, lane pool `🧩️image`/placement/home-lanes, `🖼️fixed-images`, cache-gc orphan-images/drain/images, fleet-collect leaked-images/cache-images, sidecar `🖼️image-guard`, `👓️image-lease-readers` law, doctor disk-arbitration probe and `storage.image-detached*` rules, slice-lab image detach, the `native-image-attach` lease entry, disk-watermark images/floor/sparseImages/hostBound/compact, ready image-full/short codes, the `native.publication` format stamp.
- Rust: crates image-detach, native-image-{attach,grow,shard-growth}, native-directory-grow, cache-elastic, image-shards, unit-hashes-kick, gc-once images, store mounted, session store, cache-gc macos, doctor disk-arbitration. New crate `🈵️out-of-space` keeps disk-full retry. Workspace `Cargo.toml` and `Cargo.lock` no longer name them (lock edited by hand, no cargo run).
- Renamed: `fixed.dmg` -> `fixed.dir` in all fixtures/tests; route `native-image-observation` -> `native-directory-observation`; shared-read moved to `📁️directory/🤲️shared-read`.
- Kept on purpose: `🧱️fixed` (generic directory-backed opener; legacy `NativeImage*` names, `image.json`, `native-fixed-image:` lease prefix), `🚉️land/🧊️image` (not a disk image).

## Law
`📚️library/⚖️laws/🧲️disk-image-ban`: schema, TS scan (`scanDiskImageBanV1`), language-agnostic fixture, independent Python oracle, test over the whole framework. No Rust twin (no Rust law harness exists). `ban.sh` style grep over `🧰️framework` is empty at the time of writing.

## Boot-time attach: what must change fleet-wide
- The attach ran in the installed `~/Library/Application Support/semio/fleet/entry/boot.sh` (function `attach_images`, bootVersion 45) and in the native `repo` binary (crate `semio-framework-repo-cli`, `repo replica`).
- Source `🔁️replica/🥾️entry/🐚️.sh` no longer calls it; `bootVersionV1` bumped 45 -> 46 in `🥾️entry/🟨️.mjs` so `bootRefreshDueV1` installs the new boot program from the boot channel (`entry.json` manifest pins sha256 of boot.sh/boot.ps1/boot.mjs; `boot-channel.json` follows event pins). The installed copy still contains `attach_images` until a machine pulls and verifies bootVersion 46; the channel currently shows a failing attempt (missing `🧷️sidecars/🕸️mesh/🧩️gate-closure/🟨️.mjs`), which must be fixed first or no machine updates.
- The native binary `repo` (crate `semio-framework-repo-cli`, staged by `🔁️replica/🔄️native/🦀️.rs` as `native/repo` + `repo.digest`) must be rebuilt and redeployed: it compiles the deleted Rust image paths, the budget/admission twins and the disk-watermark policy. No cargo build was run here.

## Remaining risks
- Nothing was run except import/named-export scans; no test suite was executed after the last edits. Full `repo typecheck` of the whole tree is killed by the memory warden on this host; run per module.
- `attachedImages` host-sample counter, `attaches` policy and `host.images.attached` metric still exist in ~100 files (counter is always zero); remove in a follow-up.
- Parent test source builder keeps dead mac branches; `preflight/🔣️policy.json` was reformatted.
- Rust twins changed (budget reader `filesystemBytes`, unit-hashes schema, storage-gate, test-file planner, doctor, disk-watermark admission): need cargo test on a machine allowed to build.
- `.cache/b/<id>` partitions that contain only `m` (no anchor/`image.json`) are refused by `retainFixedUnpublishedBirthV1` ("Exact inactive incomplete fixed envelope required"); a data state, healed by the dependency-heal agent.
- `learned-peaks` (`🎟️admission`) is another agent's unfinished import and can block promotion.
- Per-fork notes: `image-stack-removal-ts-{A,B,C,F1,F2,F3,F4,G1,G2}.md`, `image-stack-removal-rust.md`.
