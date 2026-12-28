# 🔁️ Sync on: the plan (census of 24 Dec 10:22, sync is OFF)

> **Done, 27 Dec 2026: sync is ON again since 03:38, do not switch it off.** All local work was copied out first, 461 clashes were merged three-way, everything was written back and is being published. Details, open points and the copies: ticket `INTEGRATE-WORKER-G1-M10-INTO-THE-FLEET` (`report.md`), `~/semio-g1-m10-integration-2026-12-27`. The live tree now changes under you: build from a sealed cut, and re-read files before editing. The rest of this page is history.

Numbers from `sync-on-census.ts` (read-only: register of this checkout against every journal). Lists: `🔁️sync-on-publish.txt`, `-receive.txt`, `-clash.txt`, `-incoming-deletes.txt`. The tree changes while others work; run it again right before switching on.

**When:** sync goes on only after the draw release build is finished; today's published state does not typecheck. Until then the figures are refreshed by a read-only count, at most once an hour.

**Count at 11:15:** 1,288 files peers added that are absent here. None under draw or stdio drawing, none of those areas deleted. Renderer: 73 new (30 code), 6 deletes (wgpu staging files, g1-m16), no clash possible for new files. Static import check of the incoming TypeScript: 13 targets still unresolved, none in the renderer (flow, remodel, course, store worker tests, dev site).

**Hard condition:** before the first draw build after a receive, exactly one of the two browser stores is on. The gate is `🚶️walk-kit/one-browser-store.mjs`, asserted by the walk journey `reload-keeps-the-drawing` (the one `release.sh` always runs): it fails when `semio-local-documents` and `semio-browser-documents` both exist on the origin. Its law test: `node --test 🚶️walk-kit/one-browser-store.test.mjs`. No green walk, no release.

**First step after sync goes on: repair what this machine replaced** (`🕳️puts-without-base-by-g1-m10.md`):
1. Turn sync on and let this tree **receive** until converged. Nothing from `restore-g1-m10/` is in the tree yet.
2. Re-merge each resolved repair onto the version just received (never copy an older merge over it), then apply it.
3. It publishes with the received version as its base, so no one is replaced blindly. A repair applied before receiving would be a put without a base: the new binary keeps its bytes in `lost/`, the old one swallows others again.
4. Only with the new binary installed.

## Do not switch on before these

1. **The new native binary is installed.** The running one (e13d499a) is the one that replaced unpublished edits; nothing here protects against that until it is replaced.
2. **The ticket's build output leaves the publish set.** `T/🚢️static-site` alone is 1,299 files, 178 MB of the 220 MB total. Move it out of the tree (or ignore it). `T/🗃️backup-dec24*`, `🧩️prepared-copies`, `🧾️edits` (about 500 files) are backups: keep them local too.
3. **The coordinator's stand-in** `withOrchestratorCapacityV1` in `📚️library/🏗️build/🌡️host-capacity/🟦️.ts` is in the publish set. g1-m02 wrote the caller; if their definition has arrived, take theirs first, else publish knowingly as a stand-in.
4. Recommended: create `.cache/f/conflicts/hold` (absent now). A clash that cannot be merged keeps the local file either way; with the hold file it is also listed by `repo replica conflicts` for a decision.

## What this Mac would publish first: 2,879 files, 220 MB, no delete

| area | files |
|---|---|
| this ticket folder | 2,004 |
| framework | 493 |
| plugins (`✏️s`) | 342 |
| hub, root files, other | 40 |

- **Over size:** the sender gate over the 629 source files reports 1 file over the line limit, 2 crates over the source-byte limit, 1 crate source-file limit and 1 debug row. I could not reproduce "36 files over size"; 129 of all publish files are over 256 KiB, mostly assets in the ticket folder. The gate is advisory: the daemon does not call it.
- **Reconstructed files, where the author's version must win:** only the stand-in above is open (`🧪️reconstructed-files.md`: stored-link is closed).
- **Peer content must not go out as ours:** files identical to a peer's version are adopted without an event, so they do not. 10 files taken from peers carry our merge or a later edit and would publish on top; check them in this list:
  - `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs`
  - `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📢️fault-notices/🦀️.rs`
  - `🧰️framework/🔨️modules/🗺️surface/🏔️terrain/📏️measure/🦀️.rs`
  - `🧰️framework/🔨️modules/🗺️surface/🏔️terrain/🚦️load-status/🦀️.rs`
  - `🧰️framework/🔨️modules/🗺️surface/🏔️terrain/🧭️legend/🦀️.rs`
  - `🧰️framework/🔨️modules/🗺️surface/🗺️tiled-map/✏️editing/🦀️.rs`
  - `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🏔️terrain-overlay/🦀️.rs`
  - `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🏷️marks/🦀️.rs`
  - `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🏷️marks/🧪️tests/🟦️.test.ts`
  - `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts`

## What this Mac would receive: 2,696 files and 66 deletes

**Correction:** the census missed files peers added that do not exist here: 1,170 more under framework, plugins and hub alone (not counted in the heading above).

These are files unchanged here since the last apply (or still holding an older published version). By area: ✏️s 1,755, 🧰️framework 579, .🧬semio 272, 🎓️teaching 69, 🌎️hub 14. Expect Cargo manifests and locks among them: no build is running while it applies.

## What would clash: 106 files (both sides changed)

By author of the head: g1-server 71, g1-m15 7, g1-m16 7, g1-m20 6, g1-m17 5, g1-m07 5, g1-m02 2, g1-m14 1, g1-m18 1, g1-m22 1. 13 of them are files we took from peers, whose heads moved on since. Where lines merge cleanly the two are merged (our version is kept under `lost/`); where they do not, the file stays as it is here and the incoming version is kept under `lost/`.

## How we switch on

1. Census again; check the four points above.
2. Back up the tree: `tar -czf ~/semio-draw-backup-2026-12-23/before-sync-on.tgz` over the paths of the publish and clash lists.
3. Remove `.cache/f/sync.json` (there is no `repo replica sync` in the native CLI; the mesh verb `sync-on` removes the same file). Then watch `repo replica status --language=en` and `~/Library/Logs/semio-fleet-replica.log`. A `rebaseline-at-risk` finding means: stop and read it; never write the confirm file without reading its count.

## How we stop within seconds

1. Write the pause file: `printf '{"version":1,"enabled":false,"intent":"deliberate"}' > .cache/f/sync.json` (needs no store and no `repo`; a healer does not switch a deliberate stop back on).
2. The pause is read between turns, and a turn can take minutes. To cut a running publish pass, stop the daemon: `kill <pid in .cache/f/daemon.lock>`. Its supervisor starts it again, paused. Appended batches stay; with the new binary an unfinished set is marked incomplete and new peers hold it back (old binaries do not).
3. What already left cannot be recalled. To correct it, publish the right content on top.

## Not verified

- That the running daemon re-reads the pause quickly enough in the middle of a long pass.
- The census applies the replica's share rules but not its other holds (size of blobs, pack checks, module holds); the real publish set can only be smaller.

## 🗜️ Packed objects and the new binary (decided 24 Dec, 17:32)

**Cause of the lost unit entries.** The installed `repo` binary (generation `7b18a53b35d4`, 22 Dec) does not see objects stored as `<digest>.z` and prunes their entries. Proven on copies; blocker `g1-m10-871`.

**Decisions.**
- Cut `27dbb94da19c`: the loss is accepted; nothing changes in its build.
- Writer (third cut): packs only if the installed generation declares `packed`; no flag. Patch `🗜️writer-packs-only-for-a-declaring-reader.patch`, applied by `a1a6fa0ee0903358a` with `python3 -I 🩹️apply-patch.py <patch>` (backup, then `patch`; no git) after `27dbb94da19c` is staged and before the third cut is sealed. About 2 GiB more disk per full draw build until a declaring binary runs.
- Binary: patch `🎓️reader-declares-packed.patch`, applied in the compiler slot (after draw's compiles) right before the build. Build and self-test only; nothing installed, published or promoted. `✋️holds.json` stays.

The binary writes `store-formats.json` into its own generation folder when it first runs a `cache gc` from there, not the installer: only the code that reads a form can then declare it.

## ❓️ For the question "install on this Mac only?"

**Before asking (from the slot).** The hold gate's tests: Rust law in `🔄️native/🧪️tests/🦀️.rs` and `📤️publication` (hold verdict vectors `✋️holds/🧪️tests/🔣️.json`), script law `🥾️entry/🧪️tests/✋️native-hold`, held-machine case in `🧪️tests/🧬️native.ts`; the declaration law in `🗑️unit-hashes/🧪️tests/🦀️.rs`; hash of the built binary and its self-test.

**Way back.** Keep generation `g/7b18a53b35d4…` (the installer keeps it while something holds it; copy the folder and `current.json` to the backup folder first). To return: write the saved `current.json` back, restart the processes that run from the new generation. No store migration: plain and packed objects both stay readable for the new code, and the writer goes back to plain by itself.

**45-minute check.** (1) No `promoted.json` appears under `<fleet store>/v1/native/darwin-aarch64/*/` for the new digest. (2) `native.json` records: what, if anything, this Mac published, with its hold state. (3) Other origins' running generation unchanged in fleet status. (4) Here: `store-formats.json` present in the new generation; no prune of fresh entries after a large start (`u/y/losses.jsonl`, `evictions.jsonl`).
