# 🏗️ Second native build: candidate 2, 2026-12-27

**Candidate 2 IS LANDED in live since 16:48:38** (431 files, landed tree `49b3586abbb38bcd87a86cc208f1a3dbd40642c74704b2c942cfda14845ced94`, on top of the member cut), and stays by the coordinator's decision. Nothing further lands without the coordinator's word. Nothing was compiled by this agent; a2067b8d1169e99e1 settles the lockfiles and runs the checks.

`candidate2-2026-12-27.trees.tar.gz` (`3868a252aced56380fe815252871e576d64ffe95d8845dd11f7ba919274b1e43`) is what was landed. Back out with `land.py candidate2-2026-12-27 --back-out` (preview first).

### Fixes made in live after landing

Back-out is three-way, so a fix on a candidate line is reported as a conflict there. Each fix is listed here; after fixes, the frozen `new` side and the reverse patch must be re-made before backing out.

| Time | File | Fix |
|---|---|---|
| (none yet) | | |

Candidate 3 is re-frozen on the landed state (16:53, 280 files, `23cb294a21994904f0432a4b764ae03d60eeda03fa24a665ae676f3515934f6f`), landed only in `~/.l/raster/second`, where it adds no linker problem (live 4, tree 4; audit 3 and 3). Candidate 4 is not yet rebased on it.

## LANDED about 17:56: `l2n-checked-2026-12-27` (l2n plus the compile fixes of frozen-check-3)

685 files, 1 merged with others' edits (raster `Cargo.toml`), tree `8b5d2a85ffa1d1d38cd05a2226815ecb487ac70681f5db5ec3355d78abddbed4`; `trees.tar.gz` `f161584dee3af566aa31fb2ca5a015b86b75ac3d0bd0c2705a231a5e193db57f`. After the write: a second preview had 0 to write; live equalled `~/.l/raster/check` over all 7294 files of the raster component closure, no lockfile differed, third-party entries unchanged. 49 files outside the closure differed, written by others after 17:37. Back out with `land.py l2n-checked-2026-12-27 --back-out`.

`land.py` now parses every TOML, lockfile and JSON file it is about to write, duplicate tables and keys included, and reports a failure as a conflict before anything is written (fixtures under `🧫️` that are invalid on purpose pass when byte-identical to the candidate's). `rebase.py` applies the same check.

Candidate 3 is re-frozen on live with l2n landed (18:17, 291 files, both of a5124e75a1a686cb5's c3 patches, preview 0 conflicting, `land-test.py` passed). One compile error is known and being fixed: paint2d, compiled in the wgpu engine-board crate, calls the scene-state crate, which depends on engine-board. Candidate 4 is not rebased yet.

`land.py` also refuses a write that would leave a registry (`🔒️dependencies.json`, `📋️build-owners.json`, `📋️project.json`) or a workspace manifest naming a path that does not exist, a new crate that is no member of its workspace, or a new project without an owner entry (added after the l2n landing left three dead entries in `🔒️dependencies.json`; removed about 18:25 in live and in the check tree). Candidate 3 is applied to `~/.l/raster/second` for compiling; candidate 4 has 8 conflicts onto it, being resolved.

Candidates 3 and 4 are frozen and both applied to `~/.l/raster/second` for compiling (not in live): `candidate3-2026-12-27.trees.tar.gz` `aed32453ce7dd1056417a3d3c7791fb7cbddc807c9d5e4732f4f0cd999e4483f` (291 files), then `candidate4-2026-12-27.trees.tar.gz` `358eae894e386b70b98c94cd94104d7a0409b8e1ff9802e50b6a5279d3fc161e` (73 files, 0 lockfiles). Both passed `land-test.py`. The only linker problem in that tree, a missing `🪤️stuck-program` import in `📚️DocumentLibrary`, comes from live, not from them.

Candidate 5 is frozen on top of candidate 4 (19:22): `candidate5-2026-12-27.trees.tar.gz` `69afaa494415d7ab00e5ba9d5fcb29c92b5cbd18e78624a293ec159813b756b9`, 29 files, 2 lockfiles. It is the editor library split into the action-bridge and export-work crates plus SVG import (`svg-import-2026-12-27.md`), built by `freeze5.py`. `land-test.py`, the member, registry, crate-limit and dependency checks passed, no third-party lock change. `~/.l/raster/second` holds live + 3 + 4 + 5 for one common compile pass after the release has linked; errors are attributed by file. Land each candidate alone, in order.

Candidates 3 and 4 were amended at 20:04 (`amend.py`): the doubled `magicErase` entry in the editor's proof table is gone from both sides, as in live. Current digests of `trees.tar.gz`: 3 `3e739ed26f4afaa4c9081bad1914b8652a56c4c77b99016b1f83e382fbb810ce`, 4 `414aa678afe42c2a81120f9ec53813486e9ed90bf73db5d388275d8cf1d948d3`; 5 is unchanged and does not touch that file.

`land.py` now runs `proofs.py` on the resulting raster editor: a new duplicate proof row or a row without a wire id is a conflict; a tool or publication newly without a proof is printed. Candidate 3 prints `importCubeFile` and candidate 4 `importPsdFile`: both are reserved imports with their own execution contract (`🎞️reserved-import/📂️file`), like `importPngFile`, so they have no first-step proof row by design.

Candidate 3 amended again at 20:42 for a2067b8d1169e99e1's assembly fix (live's `importCubeFile` publication lanes are `[Config]` only; candidate 3 removes that retained entry, because it gives `importCubeFile` its own factory). Current `trees.tar.gz`: `9e6ef48dfc8c49fb71b0af88c3f9f6a89d3fc93fadcfaef3244528325f6b6042`. It must never end up in both places; `l2n-merge-2026-12-27/raster-assembly-check.py <tree>` checks that (0 violations on `~/.l/raster/second`).

Candidate 5 re-frozen at 22:07 (`refreeze5.py`, 45 files, 2 lockfiles) with the fresh-document layer (`start.patch`) and the example-carrier check: `trees.tar.gz` `9558d465ff08c81842aff057609ce157b9d4f199ba302595d43bf97034f4f6b4`. The carrier files themselves are already in live. At 22:10 candidates 3, 4 and 5 no longer preview cleanly on live (2, 4 and 11 conflicts, from changes made in live since they were frozen): each must be rebased before it lands.

Disk cleanup 22:12: removed the superseded freezes (`l2n-2026-12-27`, `l2n-part1`, the pre-sync trees), the forward patches of the two landed candidates and the merge work trees. Kept for back-out: `candidate2-2026-12-27` and `l2n-checked-2026-12-27` `.reverse.patch`, `.sha256` and `.trees.tar.gz` (what `land.py --back-out` reads). `l2n.py`, `compose.py` and `checked.py` cannot be rerun without regenerating those trees.

Candidate 5 re-frozen at 00:10 on 28 December (62 files, 2 lockfiles) with a5124e75a1a686cb5's limits layer (`limits.patch`: 2 GiB wanted memory, sync withhold, 128 MiB saved history, no silent 4 MP fit): `trees.tar.gz` `e636ff54894a371e9542336b2b0705b9efb6fef42506be6a5e77387584dcc8b4`. `repo`'s hub lock entry for the ingress crate lost `semio-framework-pixels-resample` by hand. Not compiled.

Candidate 5 re-frozen at 00:17 on 28 December (71 files, 2 lockfiles) with `fit.files` (picture bounds, picture limit, document-load hunk, history message); the ingress crate declares `pixels-resample` again, so the hub lock line is back. `trees.tar.gz` `c624c0922cd9b568e94dbc5c2bfeb0aa552e5f21ae8550b947d80440e2bd78e6`. When rebasing: live's `document-load-effects` carries an import-landing change the tree does not; keep both. Not compiled.

## Candidate l2n: the never-landed delta (frozen 17:39, NOT landed: the coordinator decides after the current check is clean)

685 files, 29 lockfiles. `l2n-2026-12-27.trees.tar.gz` `d84104550f40a18e0329937dea94f841af91d1f464412c1eb4a332e7415a530a`; land, preview and back out with `land.py l2n-2026-12-27` as above. Built by `l2n.py` (bases and lists), `compose.py 0` (owners' decisions, then `l2n-limit-splits-2026-12-27.patch`), checked by `verify.py` and `deps.py`, records in `l2n-merge-2026-12-27/`.

| Check | Result |
|---|---|
| `land-test.py` (back-out, other edits survive, lockfiles) | passed |
| linker, import audit on `~/.l/raster/second` | 0 problems, 0 missing (live alone: 1 and 1) |
| parse of the 114 changed scripts | 0 failing |
| `#[path]`, `mod`, `include!` targets; duplicate definitions | 0 unresolved, 0 new |
| undeclared `semio_*` crates; libraries newly over limits (own counter) | 0 and 0 |
| lockfiles | no duplicate entry, no third-party change |

`verify.py` still lists 7 files with a line newer than 25 December that is no longer there verbatim: rewritten array sizes and counts, lines extended by l2n, and code moved by the limit split. Its "doubled" list is dependency lines repeated across lockfile packages. Nothing was compiled or run.

Candidates 3 and 4 are still frozen on the tree before l2n. Rebasing candidate 3 onto l2n gives 39 conflicts (brush, paint stroke, surface paint, paint host), which need the area owners; candidate 4 follows it.

## Landing gate and the second release's own tree (prepared 16:25, not run)

Live stopped linking at 16:23 (other workers' map and terrain changes). Candidate 2 lands once a550e0532e97007b8 reports that its cloned bundle tree links, and then either live links or live has the same linker problems with and without the candidate. `tree.py` answers that and builds the second release's tree in one run:

```sh
python3 -B "$T/tree.py" /Users/ueli/.l/raster/second --candidate candidate2-2026-12-27
python3 -B "$T/tree.py" /Users/ueli/.l/raster/second --compare     # judge the same tree against live again
```

It waits for 2 quiet minutes, clones the workspace copy-on-write (about 2 to 5 minutes, 210,000 files), lands the candidate in the clone only and runs the linker and audit on both. Exit 0 means the candidate adds no problem. Later writes to live cannot change the clone. The clone leaves out `.cache`, `.🧬semio`, `target` and `dist`; third-party packages stay linked to live's. It is checked for linking only: whether a native release builds from it is untested.

## What the candidates add to the raster closure (16:28, from manifests only)

Closure of `semio-hub-raster-component`, normal dependencies, authored Rust source. Live: 1,030 crates, 69.56 MB. With `raster-members-on-l2.patch` applied on a scratch copy: 898 crates, 63.82 MB, without `stdio-semio` (`SemioMembers`) and without the semio base registry. With candidates 2, 3 and 4 on top of that patch neither returns, and no added `.rs` use of `semio_s_artifact_stdio_semio::` appears. No third-party crate is added.

| Candidate | New crate | Source bytes | Lines |
|---|---|---|---|
| 2 | `semio-framework-pixels-layer-style` | 15,686 | 321 |
| 2 | `semio-framework-pixels-layer-style-render` | 48,287 | 1,033 |
| 2 | `semio-s-artifact-raster-raster-editor-mask-work` (also depends on `stdio-semio-image`, already present) | 31,930 | 278 |
| 2 | `semio-s-artifact-raster-raster-editor-store-preparation` (split out of the editor, mostly moved code) | 37,940 | 480 |
| 3 | `semio-framework-pixels-brush-tip` | 33,235 | 681 |
| 4 | `semio-s-artifact-stdio-psd` (a new stdio kind, used by PSD import and export; depends on `value` and `deflate` only) | 109,951 | 2,598 |

Whole-closure growth including edits to existing crates: candidate 2 +249 kB and 4,073 lines, candidate 3 +124 kB and 2,050 lines, candidate 4 +189 kB and 3,965 lines.

Rough core estimate, scaled from the failed release (353 MB and 963,643 functions for 69.56 MB and 994,162 lines): candidate 2 about +1.3 MB and 4,000 functions, candidate 3 +0.6 MB and 2,000, candidate 4 +1.0 MB and 3,800. Source size is a weak predictor of generated code, so only a build settles it against 268 MB and 1,000,000 functions.

Candidate 4 overlaps the members patch in the raster `Cargo.toml` (1 conflict); resolve it when rebasing on a2067b8d1169e99e1's port. All three candidates also touch the editor app and lockfiles that the port touches, without textual conflict.

## Land in one step

```sh
cd /Users/ueli/Documents/semio && T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END"
python3 -B "$T/land.py" candidate2-2026-12-27            # preview, writes nothing
python3 -B "$T/land.py" candidate2-2026-12-27 --write    # land
```

- Only the files the candidate touches are looked at. A file still at the frozen base is replaced; a file someone else edited is merged three ways (`git merge-file -p`, which changes nothing in git), and their edits stay.
- **Lockfiles are never merged as text.** Live's `Cargo.lock` is kept (a running cargo check may have refreshed it) and only the candidate's workspace-package entries are applied: new packages inserted, added and removed dependencies of existing ones. `land.py` refuses if the candidate or the result would change any third-party package, version or checksum, or if a needed crate is not held unambiguously by live's lock. 12 lockfiles are touched.
- **Any true conflict stops the whole landing before a byte is written**, and each conflicting file is named. Nothing is forced. Merged files are listed: read those after landing.
- Running it again is safe: files already landed are recognised. If a file changes while it is writing, it stops there; run it again.
- It writes file by file, so it is not atomic on the shared replica: nobody should build during the few seconds.
- A clean merge is textual. Only the build proves it.

## After landing: let cargo settle the locks, then verify

```sh
repo dependencies lock      # the repo's own lock command (`cargo update --workspace`: workspace members only, third-party versions are kept)
python3 -B "$T/land.py" candidate2-2026-12-27   # must report `0 to write` and `0 conflicting`
```

The digests in `candidate2-2026-12-27.sha256` and `freeze.py verify … landed` hold only while nobody else edits the touched files and cargo leaves the locks as written; the second preview is the check that counts.

## Back it out

```sh
python3 -B "$T/land.py" candidate2-2026-12-27 --back-out           # preview
python3 -B "$T/land.py" candidate2-2026-12-27 --back-out --write
```

The same three-way rule in reverse, so later edits by others survive; an edit on top of a candidate line is a conflict and is named.

`land-test.py candidate2-2026-12-27` checks that a lockfile refreshed with a foreign package keeps it, gains the candidate's entries, takes them only once and loses them again on back-out; and on a copy of the base that preview writes nothing, another worker's edit survives, a conflict writes nothing, a second landing does nothing and back-out restores every file. It passed.

## Compile order

`cargo check` first, cheapest crates first (ordered by how many workspace crates each depends on). Stop at the first failure.

```sh
C="repo cargo --store=shared --configuration=prototype --"
ROOT=Cargo.toml
FW=🧰️framework/Cargo.toml
RA="✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml"

# 1. framework leaf crates
$C check --manifest-path "$ROOT" -p semio-framework-pixels-jpeg -p semio-framework-pixels-adjust -p semio-framework-pixels-png -p semio-framework-pixels-layer-style -p semio-framework-pixels-layer-style-render -p semio-framework-pixels-materialize
# 2. framework workspace crates
$C check --manifest-path "$FW" -p semio-framework-surface-paint-pixel-keys -p semio-ui-scene-plane -p semio-framework-pixels -p semio-framework-surface-paint-model -p semio-framework-surface-paint -p semio-framework-manifest-arg-schema
# 3. raster leaves
$C check --manifest-path "$RA" -p semio-s-artifact-raster-raster-fault-notices -p semio-s-artifact-raster-raster-selection
# 4. kernel and plugin framework (d2)
$C check --manifest-path "$ROOT" -p semio-os-kernel -p semio-plugin-decl-app -p semio-plugin-decl-surface -p semio-plugin-reactor-app -p semio-plugin-runtime-ops-document -p semio-plugin-reactor-core -p semio-plugin-instance-typed-ops -p semio-plugin-instance-app -p semio-plugin
# 5. raster model and mutations
$C check --manifest-path "$RA" -p semio-s-artifact-raster-raster-model -p semio-s-artifact-raster-raster-diff -p semio-s-artifact-raster-raster-editor-controls -p semio-s-artifact-raster-raster-io-media-bridge -p semio-s-artifact-raster-raster-mutations-pixels -p semio-s-artifact-raster-raster-mutations
# 6. raster io, host, editor leaves
$C check --manifest-path "$RA" -p semio-s-artifact-raster-raster-host -p semio-s-artifact-raster-raster-io -p semio-s-artifact-raster-raster-import-ingress -p semio-s-artifact-raster-raster-editor-commands-paint -p semio-s-artifact-raster-raster-editor-geometry -p semio-s-artifact-raster-raster-editor-panels -p semio-s-artifact-raster-raster-editor-modes -p semio-s-artifact-raster-raster-editor-view -p semio-s-artifact-raster-raster-editor-clipboard -p semio-s-artifact-raster-raster-io-formats
# 7. raster command crates, draft preview, mask work
$C check --manifest-path "$RA" -p semio-s-artifact-raster-raster-editor-commands -p semio-s-artifact-raster-raster-editor-draft-preview -p semio-s-artifact-raster-raster-editor-geometry-work -p semio-s-artifact-raster-raster-editor-mask-work -p semio-s-artifact-raster-raster-editor-assembly
# 8. raster editor and plugin
$C check --manifest-path "$RA" -p semio-s-artifact-raster-raster-editor-content-work -p semio-s-artifact-raster-raster-editor -p semio-s-artifact-raster-raster
# 9. everything in the raster workspace, then the native release (native-release.sh)
$C check --manifest-path "$RA" --workspace
# last: the component closure the release builds, for wasm32-wasip2 (native-check.sh, hub lock file)
sh "$T/native-check.sh"
```

Then tests, after the release is known to build: `$C check --manifest-path "$RA" --workspace --all-targets`, the lists in `landing-order-2026-12-27.md`, `features-style-2026-12-27.r2.md` and `features-eyedropper-2026-12-27.md`.

Run `repo dependencies lock` (above) before the first `cargo check`; lock entries were written by hand.

## Known limits (local re-count, no cargo)

No **library** target is over. Two **test** targets are over, both already over on live, so their `test` / `--tests` / `--all-targets` runs are refused by the compiler admission; the release build is not affected.

| Crate (test target) | Measured | Limit | Before this stack |
|---|---|---|---|
| `semio-framework-surface-paint` | 305103 bytes, 5756 lines | 262144, 4000 | already over |
| `semio-s-artifact-raster-raster-editor-commands` | 283453 bytes | 262144 | already over (296351) |

The other test targets that were over are under after the splits: `pixels` 259171, `typed-ops` 261806 (338 bytes of room), `raster-editor` 228118; `runtime-ops` 260912 (measured by the split's author).

Close to the limit, library: `typed-ops` 261806, `decl-app` 249240, `editor-commands` 237765 of 262144 bytes; `editor` 213907. `editor-commands-2` has 32 of 32 files.

Also known before the build:

- `semio-framework-surface-paint-model --tests` cannot compile on live either: `✍️gesture/🪢️compaction/🦀️.rs` declares `mod tests` and the file does not exist.
- `repo limits` lock check: no new finding on the earlier candidate 2 (22 on live, 22 stacked, after the `✏️s/Cargo.lock` fix). It was **not** re-run after `stack-deps` (it needs about 600 MB, over the memory ceiling in force).
- A `.cube` above 4096 bytes is refused (candidate 3 brings the asset-backed LUT).
- UI node and publication-size limits are enforced only by compiled laws; not checked.

## What candidate 2 is made of

The patch list below built the 14:13 freeze. The current one is that freeze carried onto live by `rebase.py` (three-way merge), with `resolve.py` for six interface overlaps, the nine-to-eight `../` import fix in `picture-limit`, and live's version kept for two tests and the removed swatches file. `integrate.py` no longer reproduces it.

`python3 integrate.py --candidate2` rebuilds the tree in `~/raster-integrated` from these, in order. `*.r2` of eyedropper, d2 and the fixups are rebases onto this stack.

| # | Patch | SHA-256 |
|---|---|---|
| 1 | `port-rust-core.patch` | `8e26ee747ed65efc0739edb4b8afb98ea15ecdb08fcbcdcaf90570206037a344` |
| 2 | `features-a-2026-12-27.patch` | `b88db495f2618e2016e19907e8794c6d671f0040ca3f7e2ee09e7b7e65d89a9c` |
| 3 | `features-c-2026-12-27.patch` | `d330efd4e7632bd77a0b67b67dff5e3bbc771a7e907ba84b8639e5aecc2cf290` |
| 4 | `features-d-2026-12-27.r2.patch` | `7277f079ee04e86f52dd7302e26ceb5f05ee81edd918db9b39d1a6cb767bd5a1` |
| 5 | `features-b-2026-12-27.r2.patch` | `5c8237cd6cd3765f5a853d442e4c1d8d1736936f84f587f388a4536deca7bc02` |
| 6 | `port-ui-2026-12-27.r2.patch` (held-input and document-transfer-ref rebased on the 14:04 update) | `a6b4c3eef0c2f4006bc0fdf783f07fed287a74d61646039aad3541697fb4baa0` |
| 7 | `stack-fixups-2026-12-27.patch` | `92088943495995bc0c707265a9a89576c37d8256e5983261f695fdcdfe7e787a` |
| 8 | `mask-inverse.patch` | `c74c9278a9eaf8cf76826db082def61fd577822292f4b09d9df2c4d1f2e46ad9` |
| 9 | `features-style-2026-12-27.r2.patch` | `2c581cc1aa9535598a90269e34c80d677217e29cff28c31a2430a2a2fab712c1` |
| 10 | `features-eyedropper-2026-12-27.r2.patch` | `75cf3d0c4f6e41d953e5644b3d3fb7a25d907216db1537ccca99c59956eb7928` |
| 11 | `port-ui-tests-2026-12-27.r2.patch` | `e4c20d370eb50234693a4a98c741a3b9fa7ed28fb0f740094dbad1c187ca9769` |
| 12 | `port-ui-follow-2026-12-27.r3.patch` | `d04d7456b9e9b41172f1fbd9c9e043d429ece1bae590f37c5ddc57c849686b64` |
| 13 | `stack-fixups-candidate2-2026-12-27.patch` | `41f37883a92e1df6959714b01012a7c6aa7eebd0ad92daba8ed77c354f1c5bb6` |
| 14 | `stack-deps-2026-12-27.patch` | `0a950d1c9f2ba1045b74772837e91cf3f4d596d4758eba99a00e0ac2d172bb75` |
| 15 | `editor-store-preparation-crate-2026-12-27.patch` | `25b0674f745f5acda99753f93a2eb3bb8e320e7eedcf12d7dc98290f23e5589d` |
| 16 | `test-target-splits-2026-12-27.patch` | `a02494aa3d6023a3479fb78625484c0ecaa3dd474c0ad7cdf368efada62235f1` |
| 17 | `stack-locks-2026-12-27.patch` | `041d7d96532a62d19448244eb8ac24641d52eb7920bfc1e24d34a577d75b63a7` |
| 18 | `port-rust-d2.r2.patch` | `3f6782ed9232f019e7745981d840f9c06825cac49f00bf59fa7baa247ce928fc` |

## Candidates 3 and 4: frozen on top of candidate 2, not for this build

Each is frozen against the tree with the previous candidate landed, so land them in order, each with `land.py NAME`. All linked with 0 problems on the copy at 15:13. Not compiled.

| Candidate | Content | Files | `trees.tar.gz` SHA-256 |
|---|---|---|---|
| `candidate3-2026-12-27` | asset-backed lookup table, brush dynamics and `brush_tip` crate, engine tiles, UI memory follow-up | 280 | `df26f5bc19817db167f28895c1227ceb4996b606afbcb24e0f669feea01e1993` |
| `candidate4-2026-12-27` | PSD: codec, bridge, app and 12 binary fixtures | 71 | `1f4bcb4ac4bde4010d0bd2b96a5454fcbdc3690b24d20684e305232bd11f5887` |

Candidate 4 changes `Cargo.toml` files and no lockfile: run `repo dependencies lock` after it. Its tests are listed in `features-psd.md`. Test targets over by the last local count (candidate 3): `surface-paint` and `editor-commands`, both already over on live; not re-counted for candidate 4.
