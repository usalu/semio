# Compiler Lane Below the Short Root (g1-server-906)

## Decision
456 crates exceeded 256 characters on macOS because the darwin compiler lane lived inside the checkout (`<checkout>/.cache/x/p-<16 hex>/m/u/l/q######/...`), so every output path carried the checkout root (39 characters at the longest account name). Instead of renaming 456 crates, the lane is placed below the machine-local short root that already holds the cut store (`<root>/c`), the snapshot lanes (`<root>/s`) and the scratch overlays: `~/.l/<4 hex of the checkout path>`.

New lane: `~/.l/<4 hex>/x/p-<8 hex>/m/u/l/q######` (fence `~/.l/<4 hex>/x`, parent `.../x/p`, funded child `.../x/p-<16 hex>`). The root is 31 characters at the longest account name (`/Users/` + 16 + `/.l/` + 4), whatever the checkout root. The lane prefix drops from 81 to 66 characters.

## Where the placement lives (reused, not copied)
| Concern | Owner |
| --- | --- |
| short parent and its 4-hex id | `checkoutShortParentV1` (`🏗️build/📸️checkout-snapshot/🏠️short-base`), schema `shortBase` (`variable`, `homeDirectory` `.l`, `hashCharacters` 4), Rust twin `select_parent`, Python oracle in its tests |
| which checkout the hash names | new `repositoryShortRootV1` (cache budget `📂️paths/🏠️short-root.ts`): inside a snapshot lane the live root of `SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT`, so a lane never births an image of its own |
| which partition lives there | cache budget policy `darwinCompilerParent`: `directory` `x/p`, new schema field `placement: "short-root"` (default `checkout`) |

## Changes
- Cache budget schema (`📦️budget/🧬️schema`): `partition.placement` enum, bilingual description. Policy: `darwinCompilerParent` is `x/p` with `placement: "short-root"`.
- TS (`📦️budget/🟦️.ts`): `repositoryPartitionBaseDirectoryV1` places a short-root partition below `repositoryShortRootV1`; disjointness and the bootstrap-control overlap are judged per placement. `📂️paths/🟦️.ts` refuses a short-root id as a checkout-relative path. `🚧️fence` fences the short-root lane of the checkout as well. `🖼️full` finds the full image at its short-root directory.
- Setup (`🍎️substrate/🌱️birth/🏪️parent.ts`): creates `~/.l`, `~/.l/<hash>` (0700 when new, no group/world write demanded) and the fence `x` (exactly 0700, account-owned). The fence is private and no other partition lives below it; the fence-not-shared test stays and now asserts `x` has one segment and that no other partition carries a short-root placement or lives below it.
- Rust twin (`📦️budget/🦀️.rs`): `partition_directories` lists only checkout partitions (its three custody callers strip `.cache/b/`, which was already `Invalid` for `.cache/x/p` on macOS since the fence move); projection judges overlap per placement. New test `darwin_compiler_parent_lives_below_the_short_root_not_the_checkout`; the platform matrix test now asserts the roster excludes the parent.
- Path envelope schema (`📏️path-envelope/🧬️schema`): `Budget.shortRootHashCharacters` 4, per root `laneRoot` (`/Users/{account}/.l/{hash}` for macOS, `null` = checkout for linux and windows), macOS `cacheDirectory` `x/p-{sibling}/m/u`. `rootAllowanceCharacters` 56 now applies only to platforms without a short root. TS: `canonicalRootsV1` carries `laneRoot` and `shortRoot`; `allowanceRootV1` became `worstCaseRootV1` (a short-root platform keeps its fixed root); `laneDirectoryV1` joins below `laneRoot`. Python oracle uses `laneRoot`.
- Leaked-image reclaim (`🧹️disk-recovery/🥚️leaked-births`): new scope `compiler-lane-checkout` (`.cache/x`, `^p(-[0-9a-f]{16})?$`) beside the older `.cache/compiler/darwin` scope; the declared-partition set (and therefore the claimed backing identities) is placement-aware, so the live lane at the short root is never judged a leak, while the old in-checkout lane is obsolete (idle one hour, unheld, unmounted, foreign-entry-free, as before). Nothing is deleted by this change; no `.cache/x` exists on this machine.

## Tests
- `📏️path-envelope/📐️budget/🧪️tests/lane.test.ts` (4 pass): layout agrees with the cache policy, sibling, substrate and short-base schemas; the short root has a fixed length for any checkout root (derived by `checkoutShortParentV1`, 31 characters at the longest account); fence is private and unshared; worst codegen temporary at the worst-case root of every platform, closed form and through `cargoCompilerIntermediatePathsV1`, below 256 (macOS 220, linux and windows unchanged at 252 at the allowance root).
- `📂️paths/🧪️tests/short-root.test.ts` (2 pass) with fixture `🏠️short-root.json` and Python hashlib/pathlib oracle `🏠️short-root.py`: plain checkout, snapshot lane naming the live checkout, relative live root ignored, longest account.
- Leaked births test (7 pass): `.cache/x/p` and `.cache/x/p-<16 hex>` are listed as the obsolete checkout lane; a 40-hex name is not.
- All-package Cargo budget (`📐️budget/🧪️tests/🟦️.ts`): see Result.

## Linux and windows
Not moved. Their lane is the rust partition itself (`.cache/b/r/m/u`), not a funded sibling of a parent, and that partition is essential (its receipt anchors every read), placed through the existing `SEMIO_RUST_PARTITION_DIRECTORY` mechanism, not through a lane. Their canonical roots are short already (`/home/<16>/semio` 28, `C:\semio` 8) and neither platform had an offender (the budget measures 0). Moving only the lane there would add a second, home-based root that is longer than `C:\semio` (`C:\Users\<16>\.l\0000` is 24 characters) for no gain. They keep the declared `rootAllowanceCharacters` 56 allowance (macOS needs none). The Windows MAX_PATH exposure is therefore unchanged and still bounded by the 256-character rule at the allowance root (252). If a Windows checkout deeper than 56 characters is ever supported, the clean lever is the same `laneRoot` field of the path-envelope schema plus a `short-root` placement of the rust partition on that platform, which the schema now accepts without further code.

## Residual
`checkoutShortParentV1` falls back to `<checkout parent>/.l/<hash>` when the home lies on another device than the checkout (a clone cannot cross devices), and a `SEMIO_LAND_CACHE` override can name any root. Those spellings are not bounded by the fixed 31-character short root; the budget is declared for the default home placement, which is every macOS machine of the fleet (home and checkout share the data volume).

## Extra characters: child key 16 to 8 hex
The root move alone left 15 rows (12 packages: names of 56 to 65 characters). The funded child key is one deterministic token per parent, so it shrinks to 8 hex (`childKeyCharacters` 8 in the substrate schema, `siblingCharacters` 8 in the path envelope, sibling protocol `hashMinimumCharacters` 8 with pattern `{8,40}`; Nx shards and native caches keep 40). Sibling corpus gained an 8-hex row and a 7-hex bad row (TS, Rust, Python oracle). The obsolete-lane scope matches `p-<8..40 hex>`.

## g1-server-219 (case-sensitive lane absent)
Cause: `repo cache gc` provisions the pinned wasm-bindgen through the compiler store, but its original command was not a lane demand, so `ensureDarwinCompilerLaneV1` (zero-touch birth) was refused its birth authority and the store fell back to the case-insensitive original partition. Fix: schema `CompilerLaneDemand` is now a list of commands (`dependencies sync|ensure`, `cache gc`); `isCompilerLaneDemandV1` reads it; fixture and SQLite oracle extended (1 test, 20 expects pass). Verified live: `repo cache gc` on this machine birthed the lane by itself (`~/.l/3f08/x` 0700, `x/p` and `x/p-16c1dec9` mounted apfs) and went on to provision wasm-bindgen (cargo install compiling) without the case-sensitive refusal. The gc run was still compiling when this was written.

## Result
- Offenders (path-envelope budget over all 6636 packages, canonical roots): 456 packages / 790 rows to 0. Intermediate: 15 rows with 16-hex child key.
- `📐️budget/🧪️tests/🟦️.ts`: 4 pass (canonical roots and lane directory, all-package Cargo budget, Python pathlib oracle, codegen temporaries), 2 fail and unrelated: source paths (186 files below `.🧬semio/.../tickets`, up to 296 characters) and the generated tree (`.cache/f/code/<sha>/files/...`, 306 characters, a copy of the source).
- lane.test.ts 4 pass, short-root.test.ts 2, leaked-births 7, sibling TS 8, lane-demand 1. Rust (`repo test-rust` of the budget crate) queued behind the memory warden and was not completed; the Rust edits are compiled by nothing yet.
