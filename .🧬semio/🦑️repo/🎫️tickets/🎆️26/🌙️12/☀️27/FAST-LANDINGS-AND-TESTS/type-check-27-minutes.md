# Where the minutes of the light type check go (31 December 2026, hub, load 60 to 94)

T = this folder, F = `../FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS`. Marks: **M** measured by me, **L** read from the logs `🗑️generated/types7-*.log`, **R** read in code or notes, **I** inferred. "not measured" means no figure.

## Recommendation

1. Install the candidate. It changes nothing by itself: kept records are **off** unless `TYPES7_KEEP=yes` (M: with the variable unset it prints the same lines as the present script on an invented stage).
2. Before using `TYPES7_KEEP=yes` for a verdict that counts, run the one missing measurement (changed files on the real program, `types-kept-change.py`, 3,072 MB) and then compare a kept run with an ordinary run on two or three real stages.
3. Do **not** use a kept record without the guard: TypeScript 7.0.2 then misses errors (below).

## 1. Where the minutes go

### A stage (L)

| Stage (files) | wall, log created to last line | compiler and tool (`bounded` s) | waited for memory | copy waited | files laid |
|---|---|---|---|---|---|
| light-front-whole (424) | 687 | 512 | 0 | 0 | 3,045 |
| types-planted (400) | 1,928 | 717 | 67 | 226 | 3,901 |
| hub-executes-nothing (416) | 713 | 639 | 0 | 0 | 4,536 |
| a-new-lane (403) | 836 | 641 | 0 | 0 | 1,467 |
| any-machine-reads (408) | 2,940 | 1,072 | 0 | 0 | 1,213 |
| second-step-a-refusal (402) | 1,539 | 595 | 0 | 0 | 1,214 |

- The sum of the part seconds equals the `bounded` time within 1 s: everything inside is parts.
- 48-file parts, live side and stage side together (49 parts): median 75 s, quartiles 50 and 95 s, 6 to 220 s. One later run had 208, 185, 357, 148, 295 s and was ended at 20 minutes after part 5.
- wall minus `bounded` is waiting for the place, the importer list and the copy. The logs carry no time stamps, so these are not separable there.
- Live side against stage side: not measured (a part line carries one figure for both).

### Steps I measured (M)

| Step | Seconds |
|---|---|
| own files of the stage and `.json` neighbours | 0.5 |
| list of importers (`repo typecheck --dry-run`, 412 files) | 46.5 |
| laying the copy | not measured. I (light-front proofs): about 70 s overhead when the copy stands, about 290 s when 14,745 files are laid |

### One part: 48 files, live, one project (`library`), `GOMEMLIMIT=2300MiB`, empty record unless said (M)

| Call | wall | user + sys (processor) | parse | check | emit (writes the record) | changes | compiler total | peak MB | load |
|---|---|---|---|---|---|---|---|---|---|
| fresh | 318.5 | 153.7 | 6.2 | 272.1 | 16.7 | 3.1 | 298.1 | 2,750 | 94 |
| fresh again | 271.0 | 124.9 | 5.8 | 247.6 | 6.5 | 2.8 | 262.8 | 2,754 | 76 |
| kept record, nothing changed | 18.8 | 9.0 | 7.8 | 0.003 | 1.2 | 5.9 | 15.2 | 1,691 | 94 |

- The program: 6,453 files, 1,097,006 lines, 55.1 MB from the checkout and 64.8 MB with packages. The 48 roots are a small part of it.
- **Checking is 90 % of a fresh call**, reading and parsing 2 %.
- Processor time is under half of the wall time: more than half is waiting for a processor (load 76 to 94 on 10 cores).
- Every part checks the whole program it loads, on both sides. L: the parts of one stage load 3,756 to 5,605 files each, so 9 parts x 2 sides are about 18 checks of largely the same files (I; the union of the parts was not measured).

## 2. Kept state

### Speed

| Case | Figure |
|---|---|
| nothing changed, real program | 18.8 s against 271 to 318 s, about 15 times faster; 1,691 MB against 2,750 (M) |
| all diagnostics, real program, nothing changed | 38 lines, 24 errors, byte-identical in all three calls (M) |
| one widely imported file changed, real program | **not measured** (my 3,072 MB run was ended at 05:25 before it was admitted) |

### Is it exact, and safe? (M, `types-kept-cases.json`, 18 invented projects; official TypeScript 5.9.3 gives the same file and code pairs as 7.0.2 fresh in every step)

With a kept record and nothing else, 15 cases give the rows of a fresh call: nothing changed, body change, exported type, a type through a middle file, **a new file that takes over a resolution**, a nearer package, **a deleted file** (fallback and missing), module augmentation added and left out, same size and time with other text (validity is by content), root list changed, options changed, half a record, a record made for other roots.

**Three do not. The compiler's own judgement is not enough:**

| Case | Kept record | Fresh |
|---|---|---|
| `declare global` in a module changes, another file depends on it | **no error (missed)** | TS2322 |
| a new global declaration file collides with an old one | one TS2451 | two |
| the next call no longer names the file declaring a global | stale TS2304 | no error |

This is the case you named: a global type broken by the stage looks fine.

### The guard (in `types7-kept.ts`)

Before each call the compiler lists the program (`--listFilesOnly`). A digest is taken over every listed file that has no import or export line at its margin, or says `declare global|module|namespace` (without `.json`). A kept record is used only when the digest equals the one stored with it; otherwise the call starts empty.

- M: with the guard all 18 cases give the rows of a fresh call (`types7-kept.test.ts`, real compiler).
- M: in the program above 187 of 6,453 files are in the digest, 6 of them from the checkout.
- Cost: one more parse per call (6 to 8 s, M for parse) plus reading the program's files (not measured). I: an unchanged call about 30 s instead of 19, still about a ninth of a fresh one.
- Limit (I): the global test reads lines, not syntax. A script whose template text starts a line with `export` would be missed. 18 cases are no proof; TypeScript's incremental mode may have further gaps. Hence off by default.

### Cutting the parts

By position, one added file shifts every later part. The candidate (only with `TYPES7_KEEP=yes`) cuts the sorted list after files whose path hash says so: 24 to 48 files, the part named by that file.

- M on the 412-file list: 12 parts (30 48 48 32 35 48 29 25 31 48 29 9) instead of 9; removing one file changes 1.6 parts on average, at most 3.
- I: a first run without records therefore takes about a quarter to a third longer.
- A part without a usable record of its own takes the newest one of the same side and project with the same digest.
- `TYPES7_FIRST` still works (order is kept), but a changed head of the list changes the first parts.

`judged.py` assumes 48 by position. With kept records the candidate prints `held by part N: [files]` before each part; `judged.py.new` reads these lines and falls back to positions without them. `part N of M`, `read in part N` and `NEW SO FAR` are unchanged. `judged.py.new` was only parsed, not run.

## 3. The candidate

| File | What |
|---|---|
| `F/stage-types-7.ts.new` | the present text of 05:11 plus kept records; written by `T/types-kept-candidate.py` (run it again if the original changes) |
| `T/types7-kept.ts` | cut, store, guard, pruning |
| `T/types7-kept.test.ts` | 6 tests, all pass (M, 138 s, peak 129 MB) |
| `T/types-kept-cases.json`, `.py` | the language-agnostic cases and the raw-compiler runner: 18 of 18 as expected (M), the three above marked `kept_record_alone_differs` |
| `T/judged.py.new` | see above |

No `.sh.new`: `stage-types-7.sh` needs no change (`TYPES7_KEEP` passes through its environment).

- Verdict and three zeros: same meaning. What a call loaded is read from the list that call printed (`--listFiles`), never from a kept record. One difference with `TYPES7_KEEP=yes`: "the compiler's own" reads 0, because the list names the library files by full path inside `node_modules`.
- Live is judged whole, as before. A stage that is live already (`TYPES7_BASELINE`) keeps no records for its baseline.
- A run that was cut off keeps the record of every finished call; the next run repeats those parts cheaply and the compiler still judges what changed. No verdict is reused.
- Disk: `bounded-mirrors/types7-state/kept`, 3.2 MB per record (M), one per side, project and part, **at most 256 MB** (oldest removed). Stage records are separate per copy (`turn-8`, `turn-7`).

Install (from the ticket folder's parent `☀️27`, when no check is just starting):

```sh
F=FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS; T=FAST-LANDINGS-AND-TESTS
python3 -I $T/types-kept-candidate.py && diff $F/stage-types-7.ts $F/stage-types-7.ts.new
cp -p $F/stage-types-7.ts $F/stage-types-7.ts.before-kept && mv $F/stage-types-7.ts.new $F/stage-types-7.ts
cp -p $T/judged.py $T/judged.py.before-kept && mv $T/judged.py.new $T/judged.py
```

Go back:

```sh
mv $F/stage-types-7.ts.before-kept $F/stage-types-7.ts; mv $T/judged.py.before-kept $T/judged.py
rm -rf ~/.local/share/semio/bounded-mirrors/types7-state
```

The missing measurement (two runs, one after the other):

```sh
S=$(mktemp -d); L=<list written by TYPES7_LIST_ONLY>
python3 -I $T/bounded.py --memory=3072 --minutes=15 -- zsh $T/types-kept-live.sh $L 3 $S
python3 -I $T/bounded.py --memory=3072 --minutes=40 -- python3 -I $T/types-kept-change.py $S library
```

## A part under 2,048 MB

| Way | Memory | Time | Status |
|---|---|---|---|
| fewer files per part | 4, 9, 17, 23 files: 2,150, 2,207, 2,227, 2,348 MB (L) | more parts, each a whole check | **does not reach 2,048** |
| kept record, nothing changed | 1,691 MB (M) | 19 s | under 2,048, over 1,536; only after a first run of 2,750 MB |
| kept record, files changed | not measured | not measured | |
| lower `GOMEMLIMIT` (now 2300MiB) | not measured | not measured | I: the compiler reports 2.5 GB in use after a check, so a lower limit would mostly buy garbage collection |
| `--singleThreaded`, `GOGC` | not measured | not measured | |

I: with an empty record no part size fits, because the floor is the common program of about 5,600 files. Under 2,048 MB needs a smaller program (cutting the import graph or separate projects), not smaller parts.

## 4. Parts on workers (proposal only; R, nothing run)

What exists:

| Offer | A stage's text? |
|---|---|
| `repo fleet run typecheck`, and `repo typecheck` without `--local` | no. It carries only named live files changed in the last 10 minutes, with this machine's digest; `--no-importers` and `--all-errors` are not carried |
| `repo stage typecheck` | stage text, but in an overlay on this machine, and with the land check's compiler path |
| `repo remote-execution` | runs hermetic Bazel actions only; the type check is none |

What a part needs: peak 2,750 MB (M; logs 2,277 to 3,073), booking 3,192 (R, typecheck note), input about 5,500 checkout files of 55 MB plus the installed packages the worker already has, plus the stage's tree. A kept record is 3.2 MB and would have to travel too; its paths are relative, so worker and record need the same layout.

Proposal:

1. A fleet operation `typecheck` that takes a stage as overlay (base digests of live, stage texts), runs both sides of one part and returns rows, the loaded-file counts and the record. The verdict stays on the hub.
2. Trial for the class mark `typecheck`, one machine at a time, g1-m10 first: open only `typecheck`, send one job `repo fleet run --on g1-m10 --memory=3192 typecheck <one small live file>`, record peak, seconds, sync round and lowest available memory, close the class again. Then g1-m18. `one-job-past-a-mark.py` is the existing way of sending one job; the exact mark command I did not verify.
3. Condition from the reading of 04:40 (`why-each-worker-refuses-2026-12-31.md`): with 4 to 5 GB available a 3,072 MB booking does not fit (15 % floor). g1-m18 had median 4.6 GB, g1-m10 6.8 with a low of 2.8. So start only with 6 GB available, and expect refusals.
4. Under the gate's target of 1,536 or 2,048 MB (`type-check-figures-from-lean-builds.md`) no fresh part fits.
