# A lasting test copy that holds every program source

Program: `FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/turn-mirror-all.py` (a changed copy of `turn-mirror.py`, which is not touched).

## What changed
- Real files: every `.ts .tsx .mts .cts .mjs .cjs .js .jsx`, `package.json`, `📋️project.json`, `tsconfig*.json` below `🧰️framework`, `✏️s`, `🌎️hub` (not below node_modules, target, dist, .cache, 🗑️generated, or behind links). A folder that is real only for these keeps its other files as links.
- With them: all files of the `🧬️schema` folder beside each such source, every `.json` file a source quotes by a relative path, and every file the authorizer's lists declare.
- What the old search finds as needed stays as before (whole folders, stage text over it).
- `Mirror(stage, copy, live, lay, also={...})`: files or folders that must be real as well (all below a folder, except node_modules, target, dist, .cache, links). Import has no side effects.
- The looks run in 32 threads; a folder below the three tops is listed again only when its mtime or ctime changed; the collector of cycles is off during an update.
- The whole plan is made before the machine's copy lock; the lock is taken only when something is laid and handed on after 120 s. A source that moved between plan and laying has the plan made once more.
- Absolute or missing test paths are refused before anything (taken over from `turn-mirror.py` as mended at 02:05).
- Record format 2: a copy of the old program is moved aside and laid anew.

## The authorizer's rule that was read (`🔏️authorizers/🟦️.ts`)
- `directoryIdentityV1` (line 175) and `readNxAuthorizerSourceV1` refuse any link: a folder on the way, or the file itself. This applies to whatever the capture reads, not to package folders as such.
- Read besides imports: the `🧬️schema` folder beside each source with all below, quoted relative `.json` files (`runtimeDataDiscoveryV1`), `RuntimeDataCompanions` in the authorizer's schema (here the Go files below `🥾️bootstrap/🪟️msvc/📦️packages/`), the graph roster's files.
- So folders with a `Cargo.toml` or a manifest are not made real for that reason alone.
- `authorizer-sees-links.py <copy>` now also checks the two declared lists.

## Figures (hub, 31 December, load 50 to 90)
`--test 60` passes (also new: unnamed sources, declared files, lock turns, plan before lock, refused paths).

| | |
|---|---|
| A full copy, counted from live | 59,968 folders, 69,281 files, 70,190 links (199,439 entries), of them 39,435 program sources |
| First laying | **not finished**: 58,452 entries after 37 min, then none for 28 min; stopped at 02:10 and the unfinished `turn-5` removed |
| CPU of that run | 87 s |
| Free disk | 33 GiB before, 32 GiB when stopped (other work ran beside it) |
| Second update | **not measured** |
| Parts of an update, load 75 to 95 | check of the folder tree 7.8 s; `lstat` of 90,000 live files 14.5 s; `needed` for the birth test 9.5 s; first listing of the tree 25 to 41 s |

The 45 s goal is not shown. The parts above add to about 32 s without the looks at the copy (about 130,000 `lstat`) and without reading and writing the record; more than 45 s at this load is to be expected.

Why the laying stood still: the run had no place in `light-turns/order`. A copy without a place that gets the lock gives way at its first entry to a named one and its waiting time starts anew, so it never reaches the 25 minutes after which `gentle-copy.py` lets it go first.

## Still to do
In a quiet time (`<empty>` has an empty folder `tree`):

    python3 -I lasting-copy-trial.py <empty> <birth test>   # first laying, measured
    python3 -I lasting-copy-trial.py <empty> <birth test>   # second update
    python3 -I lasting-copy-trial.py --count
    no-write-to-live.sh python3 -I own-packages.py <turn-5>
    python3 -I lasting-copy-check.py <turn-5> <empty>
    python3 -I authorizer-sees-links.py <turn-5>

## Before swapping it in
- Every lasting copy is moved aside (`.gone-turn-N-…`, stays on disk) and laid whole on its first run: about 200,000 entries each. Lay them ahead on a free name (turn-3, 4, 9) and rename folder and `.state.json` while nobody uses the target.
- `own-packages.py` walks the whole copy at every run; with 60,000 folders its time is unmeasured.

## Not covered
- A change that keeps size, time and change time (as before).
- Files the authorizer reads as "catalogue data" (`options.catalogueData`): chosen by a collector at run time, not read from a list; a refusal there is swallowed by the authorizer.
- Paths put together from variables that lead to a data file: the file may stay a link.
- A file symlink named like a source stays a link.
