ready to land: /Users/ueli/semio-wave-sp/1203/TY2/stage (queue line `TY2 <stage> TY1`; stacked on TY1: it carries TY1's tree files as its base, so it lands after TY1 with identical TY1 hunks)

# TY2: the importer index and the generated-input staleness pass, incremental and addressed by content

## Where the time went (real runs, overlay built from TY1's stage, nice 10, BUN_RUNTIME_TRANSPILER_CACHE_PATH=0, load 50-80)
- Importer index: every overlay had its own `imports.json` keyed by (mtime,size): a new overlay read and parsed all 6.9k sources (13-42 s cold), and a warm run still walked 9.9k folders and statted 7k files one syscall at a time (3-12 s; the same walk is 4x and the stats 25x faster with 48 calls in flight on this machine).
- Staleness pass: `cargoGeneratorSourcesV1` re-resolved the Rust source set of every owner on every run (actor 34 s, framework-rs 14 s, ui-contract 7 s; cad wasm 98 s and draw 80 s when asked), a fresh `facts` map per owner, then statted every file again. 15-17 s per run for a program that reads 5 generated outputs; nothing remembered.

## Change
- `🪪️digests`: one shared digest memo per machine in TY1's store (`digests/xx.json`): (name, size, mtime ns) -> digest of the bytes, so a copy or overlay of an unchanged file costs no read. Rows are recorded only for files older than `racyMilliseconds` (3 s), so a same-size edit inside the clock resolution is never mistaken for the old bytes. Merge-on-save, bounded rows per shard.
- `🗃️store`: `openTypecheckShardsV1` generic shard memo (merge with concurrent writers, oldest dropped); the specifier memo now uses it.
- `⚡️pool`: `mapPooledV1` / `walkPooledV1` (bounded concurrency, order kept, signal stops between items).
- Importer index (`typecheckImportersV1`, now async, store instead of per-root cache): concurrent walk, digests memo, import specifiers memoised by content digest (`importers/xx.json`, folder-independent, resolved per file at use). Progress `progress.importers` / `importers-done` (files, read, known, seconds), cancellation between files. `planTypecheckV1` is async and takes the store; `repo typecheck --dry-run` passes progress and the signal.
- Staleness (`🗂️source-sets`, `cargoGeneratorSourcesV1(root, owner, {store,signal,progress,mtimes})`): the source set of an owner is remembered by the digest of everything its resolution read: bytes of every source and manifest it names, bytes of every manifest above its crates, the listing (folders, `.rs`, `.toml` names) of every folder it names, and the code of the resolver. Up to 4 variants per owner (overlays at different states share). A set with an unresolved crate is never remembered. The validation reuses its stats for `newestInput` (one stat per file, not two), shares the digest memo and listings across owners of one pass, and runs concurrently. `typecheckStaleTargetsV1` takes `{store,signal,progress}` (progress per owner, abort between owners); the verdict rule itself (older than inputs, asked time) is unchanged, so the Rust observation vectors still hold.
- Wiring: `runTypecheckV1` (store port `storeDirectory`, default shared store), `⌨️command` dry run, `🏃️local` (host-side candidates), land gates `landCheckedScriptsV1` (async, store, no cache param), `landChangesetInputsV1` (async) with its flow caller and suite-law test, edit-health adapter. Texts en/de for 5 new progress lines; policy `engine.index` + schema `Engine.index`, `IndexLawFixture`.

## Measurements (2 files whose program reads generated outputs: actor wire + manifest; 6,925 sources; everything else known, so only the passes and two closure reads run)
| | before | after |
|---|---|---|
| importer index, empty store / new overlay | 13.5 s (per-root cache) | 14.9 s first ever, then 0 reads for any copy |
| importer index, repeated | 3.0-7.1 s | 1.5-2.7 s (0 files read, 6,925 known by content) |
| importer index, another root (live) after the overlay | cold again | 4.5 s (84 differing files read), then 2.6 s |
| staleness pass, 5 owners | 15-17 s, every run | first resolution 48 s once, then 1.2-2.7 s (5.2 s while 18 fresh stage files were re-read) |
| whole run, all results known | 21.5 s | 9.5 s (two closure reads of ~1.5-4 s remain: TY1's) |
Both passes together on a repeated or overlay run: 3-4 s (before ~18 s). Cold CPU 4.4 s -> warm 0.2 s for the actor owner (10.2 s -> 0.26 s wall).

## Proof (overlay `boot-TY2`, bun, nice 10)
- New: law test with an independent Python model (`🗂️source-sets/🐍️.py`, fixture `🔣️.json`, closed schema under repo validator and Ajv): 14 steps (importer added, same-size edit, undeclared module file then its declaration, module removed, copy in another root, outputs regenerated, skipped folder, touch without byte change, rename); after every step importers and stale targets equal the model that scans from scratch, a repeat reads 0 files and resolves 0 crates, a copy of the tree reads 0 and resolves 0. Negative control: dropping the file digests from the validity makes the law test and the unit test fail. Also: set validity (bytes, manifests, listings, variants, unresolved never remembered, abort), digests (known/changed/size/time/copy/racy window/merge/bound), pool, progress and cancellation of both passes.
- Existing: typecheck main 42 pass (+1 drift law red on live, +1 wasm-scan test that times out at 60 s under load 70 and passed at load 50; both independent of this change), store, selective, closure, land (108 pass: land tests, suite-law, edit-health). Stage-restricted typecheck of the 14 touched files with TY1's engine through `--root`: only the TS2769 of `⚙️compiler/🧪️tests` (TC1b's, not in this stage).

## Open points
- TY1's `stage.json` title is 285 characters; the land reader refuses titles over 200 (`land.stage.invalid`), so `TY1 .../final` cannot land as it stands (this stage's title is shorter). Live `⚙️operations/🔣️catalog.json` also moved since TY1 staged it: TY1 needs a restage; this stage keeps TY1's bases for those files.
- Known limit: a file whose size and modification time (ns) are unchanged and older than 3 s but whose bytes changed (a timestamp restored by hand) reads as unchanged.
- The land typecheck gate itself passes no `produceInputs`, so it has no staleness pass; the pass runs in `runTypecheckV1` callers that do (fleet worker, `🏃️local`).
- Rust change: none. Not run: the Rust local planner under a fleet worker.
