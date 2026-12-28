# 🧯️ Sealed faults: named-only files, importer chains, every fault of one pass

Stage `~/.local/share/semio/sealed-faults-stage` (`after`: `b7-source-stage`, which follows `5a8-1-stage`; `tsx-loader-stage` and the publish gate are live and this stage is checked against them). Not landed. The live tree was not edited.

## What changed

Paths are below `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`.

- `⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers`
  - `🧭️sites`: `Policy.const.loadedEntryExtensions` (`.ts .mts .cts .js .mjs .cjs`), `closureLoadedByPathV1` and `closureInputsV1(path,source,installed=true)` with vectors, Python oracle and test in `🧪️tests/🧮️inputs`. It replaces the row building in the authorizer capture; the filter on separately sealed entries stays there.
  - `🟦️.ts`: a file that is only named by path and has another extension is captured with its bytes, not parsed, not followed. The walk collects faults instead of stopping.
  - `🧯️faults/` (new): fault type, chain, vectors, Python oracle, test.
  - `🧬️schema`: `CaptureFaultPolicy` (50 faults, 16 chain links).
- `🏗️build/🏛️sealed`
  - `🟦️.ts`, schema, `🔣️.json`: rows carry `chain`; `sealedNamedTextV1`; `blocked.json` keeps its present shape and `blocked-trace.json` beside it holds `chain` and `detail`; text `blockedImporter` (en, de).
  - `📤️promotion`: `captureFailureRowsV1`; capture faults and static checks are reported together; named files are skipped by every parse check; rows from the static checks get a chain from the snapshot's imports.
  - `🔁️promoter`: passes the named files on.
  - `🧯️faults/` (new): `snapshotChainsV1`, vectors, record cases, oracle, test.
  - test fixture: passes the named files on, as the promoter does.
- `⚡️caching/🗂️suites`: registers the new authorizer tests. The sealed tests are picked up by the `🏛️sealed` tree.
- No change to `🚢️fleet-status`, the trampoline or any Rust file.

## The record stays readable

- The installed native reader (`📥️readers/🏛️sealed/🦀️.rs`, `blocked_admitted`) requires exactly the six record keys and exactly `path`, `line`, `column`, `message` per row, message 1 to 300 characters. Any other key, `detail` included, makes it drop the whole record.
- `blocked.json` is therefore written with four-key rows. The direct importer leads the message: `imported by / importiert von <file>:<line>: <reason>`. It is in front because the reader cuts the shown text at 160 characters.
- `chain` and `detail` are in `blocked-trace.json`. New readers join it when its instant and row count match the record; old readers never open it.
- Side effect: today a long or multi-line reason writes `detail` into `blocked.json`, which the native reader refuses. That stops too.
- Cases: `🧯️faults/🧪️record.json` (present shape, chain, detail, unknown key, long message); the Python oracle mirrors the native rule and the test runs it on the file a real blocked promotion writes.

## Decisions

- **What decides "cannot load":** the declared extension list above. It applies only to a path named with `new URL(…, import.meta.url)` or `join(import.meta.dir, …)`. A real import is followed and parsed whatever the extension. With today's readers that means `.tsx` and `.jsx` (and other JSX-like endings the site reader accepts): the site reader only ever reports script endings, so other data kinds are captured exactly as before.
- **Same way as other data:** captured bytes, digest in the manifest, empty import map, no parse. It has its own memo shape (`named`), so a change of its bytes re-reads it without a parse, and an import added elsewhere forces a full walk.
- **The thrown error stays the original one** (message, code, lineage), with the faults attached. A missing file, if any, is the one thrown, so the existing wait-for-replication and retry logic is unchanged.
- `installed` is a third, optional parameter because the compiler toolkit capture (`installed:false`) follows fewer rows than a command closure.
- The morning's `loader=ts` on a `.tsx` file is the old site reader; `tsx-loader-stage` and live read `.tsx` with the TSX loader, so without this stage the named NodeGraph files are followed into the renderer instead of failing.

## For the "change sets" session

No exported name changed or was removed. **Results of fixed functions that do change with this stage:**

- `closureInputsV1` is new. A row with `use:"count"` is an input the capture does not parse or follow.
- The rule behind `requireNxAuthorizerEntrySitesDeclaredV1` is the same function, but the capture no longer hands it counted files: a computed site in a file that is only counted is not refused.
- `syntaxRowsOfSnapshotV1`, `missingExportRowsOfSnapshotV1` and `strictParseRowsV1` are unchanged; the promotion no longer hands them counted files.
- `current.json` and `<digest>.json` keep their format. Import maps of the manifest now follow source order, and a counted file has an empty one, so digests move once.


- New: `closureInputsV1`, `captureFailureRowsV1` (promotion), `nxAuthorizerCaptureFaultsV1`, `nxAuthorizerCapturedNamedV1` (authorizers), `snapshotChainsV1`, `sealedNamedTextV1`, `sealedBlockedFilesV1`, `sealedBlockedJoinedV1`, `closureLoadedByPathV1`.
- `SealedEntryV1` gained `blockedTrace`.
- Result types only gained optional fields: `SealedRowV1.chain`, `SealedCandidateV1.data`. `nxAuthorizerImportProjectionV1` gained a trailing optional parameter.
- `captureFailureRowV1` still returns one row.
- **Action:** a check that calls `syntaxRowsOfSnapshotV1` (or the other row functions) on its own capture must leave out `nxAuthorizerCapturedNamedV1(captured)`, or it reports faults the promotion ignores.

## What "cannot be loaded" means

Only a path named with `new URL(…, import.meta.url)` or `join(import.meta.dir, …)` whose ending is not in `loadedEntryExtensions`: today `.tsx` and `.jsx` (and endings like `.mtsx` that the site reader accepts). Every real import is followed and parsed, `.tsx` with the TSX loader. A path built at run time is no row; its refusal names file and line as before.

## Missing exports in `.tsx` and `.jsx`

`missingExportRowsOfSnapshotV1` scanned every file with the `ts` loader and passed over a failure, so a file with JSX was never checked. It now reads each file with `closureSourceLoaderV1` (imports and export table, `.jsx` and `.cjs` included). A file that still cannot be scanned is answered with its syntax rows (the scan error if the transform finds none). Name and result shape are unchanged; callers can now see rows for `.tsx`/`.jsx` files and syntax rows from this function. The promotion hands it only files without syntax rows, so nothing is doubled. Cases in `🧪️tests/🔭️named-exports` (TypeScript compiler as oracle): JSX with a missing export, with all present, a JSX file, a generic arrow in `.ts`, and an unscannable importer and target.

## Faults one pass cannot find

- Anything only a faulty or missing file imports or names.
- A second parse error in the same file (one capture fault per file).
- While the capture has a fault: unresolved imports, missing schema constants, missing exports, the strict loader parse, undeclared computed entry sites, undispatched worker roles, the load check and the self-check. They run only after a clean capture. The strict loader parse still reports one failure of its own.
- Faults beyond 50.
- An error that aborts the walk (size bounds, symlink or ancestry refusal, transient host failure) ends the collection. The faults found until then are reported with it. An error in the graph companions of a command closure, after both walks, is still reported alone.
- Faults of other entries: each entry is its own promotion.

"Nothing is promoted while one fault remains" is unchanged. The existing fallback to last proven bytes is unchanged too.

## Checks run

| Check | Exit |
|---|---|
| `python3 -I …/authorizers/🧯️faults/🐍️.py` (4 cases) | 0 |
| `python3 -I …/sealed/🧯️faults/🐍️.py` (5 chains, 5 record shapes) | 0 |
| Bun transpile of every staged `.ts` (syntax only), 11 files | 0 bad |
| Relative imports of the 17 test files resolve in composition or live (unresolved names left are string literals in fixtures) | 0 |
| `bash -n sealed-faults-tests.sh` | 0 |
| `sealed-faults-compose.py` (450 paths) | 0 |
| `python3 -I …/🧮️inputs/🐍️.py` (3 cases, both values of `installed`) | 0 |
| `closureInputsV1` run once on the 3 vectors in a scratch copy, both values | 6 of 6 equal |

## Not run

No stage test, no typecheck. **The TypeScript tests have never run.** The stage holds no Rust change.

## One command

```
bash "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/EVERY-WORKER-READY-AND-SELF-HEALING/sealed-faults-tests.sh"
```

It composes `5a8-1-stage`, `b7-source-stage` (three-way where live moved under it: `Cargo.lock`, `📥️installation/🟦️.ts`, the partition retention, so `b7` needs a rebase before it lands) and this stage into `sealed-faults-check-stage`, runs each file in its own `repo stage test` and exits with the number of red files. It runs 17 files, some of them heavy (`🗂️store`, `🧭️closure-law`).

## Behaviour to watch

- A missing import now costs a whole walk per attempt, not a partial one, and the walk is repeated by the replication wait. If promotions during replication get slow, this is why.
- Parse faults that accompany a missing file are recorded only after the wait for that file ends.
- A process entry that is `.tsx` and named only by path would now be missing its imports in the snapshot. None was found in the repo product by a literal search; the load and self-check would show one that the entry evaluates.
- Other unlanded stages also touch `sealed/🟦️.ts` and the caching suites table: whoever lands second has to rebase.
- Door closure headroom (`🧪️tests/📏️closure`) sees two small new modules.
