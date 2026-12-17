# g1-m02 readiness stage native: damaged Rust toolchain (2026-12-17)

## Fault
`/Users/Shared/semio-store/v1/origins/g1-m02/ready.json`: stage `native` failed 82 times with `rustup component list --toolchain nightly-2026-07-20-aarch64-apple-darwin --installed exited with status 1` and the stderr `error: Missing manifest in toolchain 'nightly-2026-07-20-aarch64-apple-darwin'`; the line before it in the tail is `nightly-2026-07-20-aarch64-apple-darwin unchanged - (error reading rustc version)`. The worker already degrades (tools and cargo withheld, retry in the background), so it did not loop hot, but it could never recover.

## Root cause
`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🦀️rustup/📥️installation/🟦️.ts` (generation provisioning) runs `rustup toolchain install` and then `rustup component list --installed`. A toolchain directory without its channel manifest (an interrupted install, a full disk) makes Rustup answer `unchanged` for the install, so nothing repairs it, and the component check fails with a raw Error ("Internal error") on every attempt.

## Fix
- Schema `Protocol.const` of the rustup schema: `toolchainManifest`, `brokenToolchainMarkers` (`Missing manifest in toolchain`, `error reading rustc version`, `is not installed`, `does not contain component`), `updateHashDirectory`.
- New `📥️installation/🩹️repair/🟦️.ts`: `rustupToolchainBrokenV1` (marker match) and `repairRustupToolchainV1` (removes the toolchain directory and its `update-hashes` file when the manifest is missing, or when forced; idempotent).
- Installation: repairs an incomplete directory before the install, and when the component check fails with a broken-toolchain marker it removes the generation, reinstalls once and checks again; any other fault (network, disk) is rethrown unchanged.
- Tests (`🧪️tests/🩹️repair/`): vectors `🔣️.json`, independent Python oracle `🐍️.py`, `🟦️.test.ts` (3 pass, includes real directory repair and a second call that changes nothing).
- Not run: the full pinned install (needs a network and the Rust partition); m02 picks the change up from the replica at its next stage-native retry (`nextAttemptMs` in `ready.json`), then the 82nd+ attempt shows whether it recovers.
