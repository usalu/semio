# 🗂️ The mutation authority has a file per root (31 December 2026)

Stage `~/.local/share/semio/mutation-authority-has-a-file-per-root-stage`, not landed. State at 06:35: **built, not proven** (no test of it has run; two runs wait with the keeper).

## The fault

`✨️derive/🔣️mutation-authority.json` held four file names and, for all mutation roots, their domains and component sources. Every `MutationLeaf` and `Mutations` derive read and tracked the whole file and put its digest into the expansion (`workspace_token`). One line for one root made every deriving crate stale.

Counted by reading (`mutation-authority-stage/who-reads-what.py`, 4,494 crates of the hub list, library roots only, crates above not counted): **1,215 crates read the old file**; after the split **6 read glTF's shard**, the one a new glTF line changes.

## Design

- `✨️derive/🗂️mutation-authority/🔣️.json`: the common file (four names, schema `…mutation-source-authority/v2`).
- `✨️derive/🗂️mutation-authority/🧬️<16 hex of sha256(root)>.json`: one shard per root: `root`, `mutationDomainOwners`, `mutationAggregateSources` (`null` where the taxonomy declares nothing; a declared entry is never empty).
- The old file is deleted; no reader accepts it.
- A derive reads and tracks the common file and its own root's shard; an aggregate also the shards of its component sources.
- `workspace_token` and `taxonomy_path` come from the common file alone, so a leaf and an aggregate of any root agree.
- Names are hashed because mirrored names reached 268 UTF-16 units (limit 256); hashed paths are 104.
- Generator: `✨️derive/🗂️mutation-authority-index/🟦️.ts`; `generate`, `preview-generated`, `check-generated` are no longer cached, since a new mutation directory is an input no file list names.

### Roots that are not registered

Every `🧬️mutations` directory with Rust source below it gets a shard, registered or not (669 shards; all 268 directories that derive are among them). A missing shard is a compile error that names the generator; it is never read as "no domains".

Why not "absent means none": a derive would have to notice the file appearing later. `proc_macro::tracked::path` on a path that does not exist puts it into the dependency file, and cargo treats a unit with a missing listed file as stale every time (read from cargo's behaviour, not measured here). Not tracking it keeps a stale result. The schema document index refuses a missing shard too (`mutation_schema_index_shard`). So the file exists for every root, and each tracked path exists.

Price: a new mutation directory needs `repo run @semio-tech/dsl-derive-rs:generate` before it compiles.

## What else changed

- Offload planner (`offload/🗺️paths/🟦️.ts`): `mutationAuthorityShardsV1` adds to a job the shard of each deriving source's own root, and the component shards for an aggregate source only. Without it a source that joins a unit would lack its shard on the other machine.
- A job's file list (read, lines 332-341): reached sources, manifest, recorded reads of the dependency file, markers and those shards. Not the folder. Test "the shards of a deriving file …" asserts that a foreign shard changed or added leaves the inputs equal (**not run**). No list in the library's `⚡️caching` or `🏗️build` names the folder (searched). Two exceptions, both older than this stage: when the sources cannot be followed the planner walks the whole tree (line 337), and the derive project's test input `reads` (`dsl/**`) covers the folder.
- `taxonomy.json`: generator contract `mutation-source-authority` (output is the folder).
- The expansions differ from before in the tracked paths, one more `include_str!` for the shard, and the token value (it is the digest of the tracked common file). Not proven by a run.

## Files and sum

689 files in `tree/` (670 authority files; 4 other new ones: generator, test, oracle, cases; 15 changed) and 1 delete. All bases equal live at 06:10, with glTF's line (live's projection `a44969c348dd…`).

Sum (`stage-sum.py`) `376a1380e204c889f21522878e6b7b42bd36d2e2482742677487adafdb2803ba`, 690 rows: 689 files and 1 delete.

`mutation-authority-stage/refresh.py` rebuilds taxonomy edit, authority files and `stage.json` from live, and fails unless generator and Python oracle agree and the shards merged equal live's old file. Its last run passed. It works only until the landing.

## Tests and papers

| What | State |
|---|---|
| Green: `🗂️mutation-authority-shards`, `🗂️schema-index-shards`, offload `🗺️paths`, `🔖️derive` | waits, keeper job `mutation-authority-has-a-file-per-root-stage-3edf7e1e-1798693284681` |
| Red on live's text: the changed `🗂️mutation-authority-shards` and `🗺️paths` | waits, CHECK-ONLY stage `…-red-CHECK-ONLY-stage`, job `…-a40814b7-1798694449212` |
| Results | `~/.local/share/semio/light-turns/jobs/<id>.log`, `light-keeper.py status` |
| `🛂️mutation-source-authority/🟦️.ts` | a script without a test call; the light line refuses it; not run |
| Rust tests and expansion tests | not run (worker) |
| Reach (`stage-reach.py`) | **STOP**: contract 0, rust 0, native 1 (`taxonomy.json`), worktree 0; moves no graph version; the sync digest sees the planner |
| Unsent copies | g1-m05 holds one of 20 December of `🪪️mutation-leaf-attrs-and-schema-index/🦀️.rs` |
| Tools (`landing-renews-tools.py`, exit 1) | **renews the workers' tools** (planner and `taxonomy.json`): needs a window |
| Services (`restarts-services.py`, exit 0) | restarts nothing |
| Types, would-promote | not run; `fast-landings` through the coordinating session |

## Landing steps

From `landing-steps.py` (679 program files, tests left out):

1. 672 new files: the generator, the authority files, the fixture. Nothing on live reads them yet.
2. 7 changed files: derive sources (3), derive schema and project file, planner, `taxonomy.json`; the tests with them, and `macro-files.py` of change-sets.
3. Last, the deletion of `🔣️mutation-authority.json`.

Before step 1: run `refresh.py`, since a taxonomy line for a mutation root that landed meanwhile changes the authority files (and the sum, so the tests again).

## The whole-tree fallback of the planner

Measured with the planner's own `reachedFilesV1` over live's sources (`mutation-authority-stage/fallback.ts`, crates of the hub list): **norm 0 of 1,139 crates, bim 0 of 265** would take it (595 and 193 of them derive; the largest closure has 1,059 files, the limit is 8,192). This says what the function answers for the sources; it is no record of jobs that were sent.

## Worker checks (turns from `remote-exec`, never on the hub)

Folders lie in `~/.local/share/semio/` (`folder.py` lays them for the split). Environment: `SEMIO_FLEET_RUN_FALLBACK=off SEMIO_REPO_SELF_REINSTALL=off`; `H=$HOME/.local/share/semio`, `W='✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model'`.

```bash
repo --language=en fleet run --on <worker> cargo carried --platform=darwin-arm64 --source=$H/mutation-authority-tests-folder --action=test --configuration=prototype --parallelism=1 --lib --packages=semio-os-kernel-dsl-derive-expand --filter=mutation --output=$H/mutation-authority-tests-out .
python3 -I <this folder>/mutation-authority-stage/probe.py $H/mutation-authority-pair-live-folder $H/mutation-authority-pair-live-probe-folder
python3 -I <this folder>/mutation-authority-stage/probe.py $H/mutation-authority-pair-split-folder $H/mutation-authority-pair-split-probe-folder
repo --language=en fleet run --on <worker> cargo carried --platform=darwin-arm64 --source=$H/mutation-authority-pair-<live|live-probe|split|split-probe>-folder --action=build --configuration=prototype --parallelism=1 --lib --packages=semio-s-artifact-bim-model-mut-any-35,semio-s-artifact-bim-model-ramp-runs --output=$H/mutation-authority-pair-out "$W"
```

Run the four in that order on one worker. Expected: on today's text the probe line compiles both crates again; with the split neither. `cargo.log` shows compiled or restored; the sha256 of `.rmeta` and `.rlib` stay in the worker's lane and need a look there. Both crates have 512 crates below them (inferred: mostly restored from the shared cache).

## For change-sets: `LOGICAL-…/macro-files.py` (not edited here)

1. `AUTHORITY=D+"🔣️mutation-authority.json"` becomes `AUTHORITY=D+"🗂️mutation-authority/🔣️.json"`.
2. In `needed`, first thing inside `for r in trees:` (with `import hashlib`):

```python
own=[r]
while own:
    m=own.pop();shard=D+"🗂️mutation-authority/🧬️"+hashlib.sha256(m.encode()).hexdigest()[:16]+".json";want(shard)
    if isfile(shard):own+=json.loads(read(shard))["mutationAggregateSources"] or []
```

It must land with this stage; without it `crate-folder.py` refuses every folder with a deriving crate.

## Cache keys that change once at landing (inferred, not counted)

The expansion library and the proc-macro crate change, so every crate that uses any of their macros (`MutationLeaf`, `Mutations`, `CompositeMutation`, `DslArtifact`, `diff_text`, `diff_binary`) and everything above is compiled once. A deriving unit also declines offload once, until a local compile has recorded the new common file. The planner is a tool file.

## Roll back

Land the reverse: the 15 changed files and the deleted `🔣️mutation-authority.json` from the stage's `base/` (the file's text of 06:15, with glTF's line), and delete the 674 new ones.

## The same pattern elsewhere (not repaired)

Read only. Distinct contents in the journal of the last 14 days times direct readers. Readers of the schema shards are counted by crate folder, so approximately.

| Product | Crates | Contents | File | Read by |
|---:|---:|---:|---|---|
| 4564 | 652 | 7 | `🗂️schema-document-index/✏️s/🔌️plugins/📕️norm.json` | every mutation leaf of norm |
| 1298 | 118 | 11 | `…/🗄️stdio.json` | the same, stdio |
| 970 | 194 | 5 | `…/🏙️bim.json` | the same, bim |
| 402 | 67 | 6 | `…/🔋️energy.json` | the same, energy |
| 208 | 16 | 13 | `…/🀄️wfc.json` | the same, wfc |
| 84 | 7 | 12 | `🧱️block/🔨️modules/🔀️exchange/🖐️5d/🧪️tests/🔣️catalog-geometry.json` | `include_str!` |
| 62 | 31 | 2 | energy `📸️snapshot/🧬️original/🧪️tests/🧫️fixtures/🔣️.json` | `include_str!` |

The schema document index is the one worth a split next: one shard per plugin, read by up to hundreds of crates (per root or per `$id` would narrow it). The other include targets are test fixtures and stay below 32. Not examined: files read by macros that take a path argument beyond `owned_json_file!` (print only), build scripts with computed paths (each found one serves one crate), TypeScript packages and target inputs (`taxonomy.json`, 20 contents in 14 days, is named by 25 `📋️project.json`). `Cargo.lock` (293 contents) and `📋️build-owners.json` (92) change often; the latter is a marker the derives only look for, not a tracked input.

## How the worker check is proven (agreed with `remote-exec`, 13:45)

- Not by `fresh` in `cargo.log`: it is false for every crate of every carried job, compiled or restored.
- By the cache server's record on the hub: `wave-of-crates.py '<begin>' <minutes> <rows.jsonl>` from the checkout root, started BEFORE the first job. The record drops entries later, so it cannot be read afterwards.
- The first job has to show that new crates of that machine arrive in the record. If none does, stop.
- The record names the machine, not the job: nothing else of ours compiles there during the five jobs, and the begin and end of each job are noted, so that a crate of the machine's own builds can be told apart.
- Stop after the first job if most of the 512 crates below do not come from the cache.
- The turn comes when the stage's own tests are green.
