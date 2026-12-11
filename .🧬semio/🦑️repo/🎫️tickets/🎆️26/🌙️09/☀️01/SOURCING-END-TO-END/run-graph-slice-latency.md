# `repo run <generator target>` without a project graph slice

## Problem
`repo run <project>:<target>` plans through the host graph service, and the plan reads a project graph slice (owner inventory, owner reads, fact verification, seal and fleet publication). A generator that typecheck or the dev launch asks about pays this even when nothing it reads or writes moved.

## Measurements before (this machine, load 8-10, 10 cores, 3 peer edits in the tree)
`repo run @semio-tech/assets:build --dry-run`, closure of 10 owners:

| Phase (warm second call, seconds from start) | Time |
| --- | --- |
| start, import gate | 3.6 |
| slice worker boot, capacity, registry | 33 |
| inventory of the tree (82162 observations, memo and journal) | 25 |
| taken 9 of 10, owner round (heavy owner `@semio-tech/framework`, 68352 rows, child process) | 31 |
| facts hold, seal, publication to the fleet | 17 |
| plan answered | **110.7** |

Cold first call: 533 s in total (slice about 110 s, then capacity waits and 10 compiled units).
`graph-sealed-selection` answered `refused: unsealed` for every call: this machine holds no sealed generation of the whole workspace and sealing one takes hours, so serving from the sealed generation cannot help here. The owner memo is per owner and all-or-nothing: 4 to 7 changed files of peers in `@semio-tech/framework` (one owner with 68k rows) re-infer the whole owner (admission 22 s, inference 28 s) although none of them is an input of the target. Under the 700 s incident the same owners were re-read cold under heavy churn.

## Design: generator receipts (`🏗️build/🏭️generator-receipt`)
The taxonomy already declares, per generator, the files it reads (`inputPatterns`) and the roots it writes (`outputRoots`). A generator whose inputs are all declared is a function of exactly those bytes, so no graph is needed to know that it is up to date:

- After a successful plain `repo run <generator target>` (the plan said up to date, or the run succeeded) one receipt is written to `.cache/f/generator-receipts/<sha256(target)[0..32]>.json`: `{version, target, context, inputs, outputs}`.
  - `context` = sha256(target, `SEMIO_BUILD_MODE`, platform, arch).
  - `inputs` / `outputs` = sha256 of the lines `name NUL fact LF` in UTF-8 byte order of the name; a file is its sha256, a directory is `directory` (members only under output roots), a missing path is absent. Input directories carry membership only, so outputs below an input glob never enter `inputs`.
  - A cargo-owned generator also reads the sources of its crate closure (the same file set typecheck already uses, `generatorSourceFilesV1`).
- Before anything else (before the cargo manifest gate, the import gate, the plan request) a plain `run <target>` computes the same digests. Equal to the receipt: the run is answered "Up to date ... no project graph was read" (en and de), exit 0. Any difference goes to the ordinary plan and, on success, rewrites the receipt.
- The receipt keeps nothing when a declared input moved while the run was under way (inputs before and after must be equal); outputs are taken after the run.
- Not eligible, handed to the ordinary plan: any extra argument (`--skip-cache`, `--dry-run`, `:configuration`), a contract with `inputDiscovery` (one: the registry catalog), a tree with a symbolic link, more than 50000 entries or 256 MiB, a receipt that fails its schema, any fault other than a cancellation. `--skip-cache` is the way to force the full path.
- Schema first: `🧬️schema/🔣️.json` holds the policy, the receipt schema and the texts.

`typecheck` preparation (`produceTypecheckInputsV1`) and the dev launch call exactly `repo run <target>`, so they take the fast path unchanged. `readGeneratorContractsV1` gained an optional `discovered` flag and `generatorSourceFilesV1` was extracted from `typecheckStaleTargetsV1` (same files, now shared).

## Measurements after
Same machine, same target, plain `repo run @semio-tech/assets:build`, real run:

| Call | Wall | Graph slice |
| --- | --- | --- |
| first (no receipt, ordinary plan, records the receipt) | 329.7 s | read, as before |
| second (receipt) | **11.9 s** | none |

Warm path before: about 110 s to the plan plus the snapshot capture; after: 11.9 s, of which 8.2 s are the source snapshot capture of the door for `run` (184494 files, `📸️snapshot`) and 1-2 s startup; the receipt check itself is under 0.3 s (digest of the declared inputs and outputs). Speedup of the graph part: 107 s to 0 s; end to end about 10x, and independent of peer churn (the 700 s case) because unrelated edits no longer matter.

## Tests (`🏭️generator-receipt/🧪️tests`, `repo test-file`, 6 pass)
- `🔣️.json` corpus of digest cases (empty, one file, missing paths, directory with and without recursion, emoji and astral and U+FE0F names sorted by UTF-8 bytes, binary bytes, overlapping paths, output roots) checked against the independent Python model `🐍️.py` (hashlib, no shared code).
- Lifecycle on the real contract of `@semio-tech/assets:build` in a scratch root: fresh only after a record; unrelated file keeps it fresh; release mode, an edited input, a hand-edited output and a grown output directory break it; re-record restores it.
- A success is not recorded when an input moved during the run; a broken receipt and a symbolic link hand the run back; only plain `run` of a declared, non-discovering contract is eligible; cancellation propagates; texts exist in en and de.
- Neighbouring suites still pass: generated-inputs, scheduler single-flight. Unrelated failures seen in the same run (peer edits): `.d.mts` declaration drift of `🕸️graph/📥️inference`, typecheck policy schema `preparationBudgetMs` (not in the closed schema), incremental real-ports test, two TS2769 errors in `generated-inputs/🧪️tests/🟦️.test.ts` and `work-class` tests.

## Residual
- Non-generator targets still read the slice. The general form is the same idea at task level (a receipt of the plan's task keys with the input facts of the closure); it needs per-project attribution of observation rows, which inference does not produce, because owners are inferred and invalidated whole. The heavy owner `@semio-tech/framework` (68k rows) is the real cost under churn: 22 s admission plus 28 s inference per edit of any file below it. Row-granular owner facts are the next step.
- 8 s of the 12 s warm path are the snapshot capture of the door; a receipt hit could skip it, which needs the door to ask the receipt before capturing.
- A receipt does not see changes of tool versions that are no declared input; `repo run <target> --skip-cache` forces the full path and refreshes it.
