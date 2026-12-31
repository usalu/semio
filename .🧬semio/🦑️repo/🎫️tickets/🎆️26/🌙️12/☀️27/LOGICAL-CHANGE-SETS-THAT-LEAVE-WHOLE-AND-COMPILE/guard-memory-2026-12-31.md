# Memory of the change guard, 31 December 2026

Stage `~/.local/share/semio/guard-memory-stage` (not landed, guard not switched on). Script `guard-memory.ts` beside this page.

## How to run

```
cd <this folder>
nice -n 19 bun guard-memory.ts <empty|index|guard|nogit|parser|apart|resident|digest|facts> [guard-memory-stage]
```

One JSON line per run. `peakMB`/`restMB` are resident set (RSS), at peak (sampled every 20 ms) and after three forced collections; `footprint` is `/usr/bin/footprint` of the same process at rest. Bound `GUARD_MEMORY_BOUND_MB` (1500). `digest` compares only over one frozen store: clone each `v1/origins/*/segments` with `cp -cpR` and set `GUARD_MEMORY_STORE`.

## The journals (measured)

1,114,850 events over 622,690 paths, 391 MB of segments, 780,203 distinct digests, clocks from 28 November to 31 December. 369,942 paths (59 %) are `.git/objects`. The brief's 620,000 events and 200,000 paths are no longer the size.

## Before and after (measured, load average 60 to 110 on the hub)

"Above empty" is minus an empty bun process (RSS 18 to 19 MB, footprint 7.8 MB).

| Part | Which | RSS at rest | RSS peak | RSS above empty | Footprint | Time |
|---|---|---|---|---|---|---|
| index, all paths | live | 737 to 753 | 753 | about 730 | 270 to 607 | load 17 to 44 s |
| index, all paths | stage | 205 to 255 | 213 to 255 | 186 to 236 | 82 to 105 | load 38 to 53 s |
| index without `.git/` | stage | 199 | 199 | 181 | 59 | load 41 s |
| index, only what the guard can ask | stage | 144 to 159 | 164 to 172 | 126 to 141 | 48 to 61 | load 31 to 47 s |
| parser in the process | live | 214 to 261 | 263 | 196 to 242 | 56 to 73 | 12 to 24 s for 534 files |
| caller of the parser apart | stage | 98 | 98 | 80 | 13 | 23 s for 534 files |
| guard modules, 534 files parsed, index | live | 868 | 868 | 850 | 484 | 23 s |
| the same, parser apart, guard paths only | stage | 224 | 226 | 206 | 52 | 41 s |

Processor time of the load: 3.2 s live, 4.3 to 5.7 s stage (measured, one or two runs each). Wall time is dominated by the hub's load and `nice -n 19`; a fair comparison of speed was not possible here.

### Against the target of under 120 MB above empty bun

- Footprint: met (40 to 53 MB above empty for index plus guard or parser caller).
- RSS: **not met**. The index with the guard's paths alone is 126 to 141 MB above empty at rest, the combined run 206 MB.
- Inferred: much of the RSS is freed pages macOS has not taken back and clean code pages of bun. One probe showed footprint falling from 44 to 18 MB after `Bun.shrink()` released the index while RSS stayed at 156 MB. The heap after loading is 32 MB with the guard's paths and 91 MB with all paths (measured with `bun:jsc`).
- A 16 GB machine was not measured.

## Same answers (measured)

Two processes, one cloned snapshot of the real journals, live code and stage code, no `keeps`: 623,361 paths, 1,115,910 events.

| Digest | live | stage |
|---|---|---|
| `paths(0)`, in order | `5c8d1e0b…fca1a3a8` | `5c8d1e0b…fca1a3a8` |
| `head` and `history` of every path | `c7bbeb0b…73f0f` | `c7bbeb0b…73f0f` |

Parser: `typescriptFactsV1` in process and in the child give digest `7fffb8e2…8cc0` over the same 534 files.

## What the stage changes

| File (below `🔨️modules/🤝️shared-worktree`) | Change |
|---|---|
| `🧩️change-group/📇️journal-index/🗜️packed/🟦️.ts` (new) | paths as a tree of name bytes (hex names packed), digests once as 32 bytes, events as number columns in blocks, one chain per path |
| `🧩️change-group/📇️journal-index/🟦️.ts` | same exports; segments read in 256 KB portions; new optional `keeps(path)`, default all; new export `JOURNAL_PORTION_BYTES` |
| `…/🧪️tests/🟦️.test.ts`, `🐍️.py`, `🧫️fixtures/📇️index.json` | equal and unsorted clocks, delete and link without digest, portion border inside a character, a line longer than a portion, replaced segment, cancel in the middle, lone surrogates and hex names, `keeps`; the Python oracle digests the large stores |
| `🧩️missing-half/🔌️adapters/🧒️apart/` (new: `🟦️.ts`, `🏃️run/📜️script.ts`, tests, fixtures) | `typescriptFactsApartV1`, a synchronous `SourceFactsV1` in a child that is ended after 15 s unused and replaced when lost |
| `🧩️change-group/📮️courier/🔌️adapters/🟦️.ts` | parser apart; keeps everything but `.git/` |

Differences in behaviour (read from the code):

- A refresh now adds events while it reads. A question asked during a running refresh can see part of a segment; before, a segment appeared whole. All present callers await the refresh first.
- A cancelled or failed read keeps what it has read and goes on from there.
- `history` builds new objects at every call.

## Callers of the index (read)

| Caller | Asks | How far back | Paths asked |
|---|---|---|---|
| guard: `🔌️adapters` `guardPortsV1` → `guardJournalV1` | `history` (`received`: origin of the first put of a content; `named`: these bytes, others, never) | 400 days | shared source and what it refers to |
| compile gate, in `fourth-step-of-set-gate-3-stage` | `history` (last put of a member), `paths(0)` filtered to scripts | 400 days | every script, fixtures and ticket scripts included |
| courier worker and hub | `history`, `history(…).at(-1)`, `.length` | 400 days | announced and changed files |
| `🪦️lost-lines` `auditStoreV1` | `paths(since)`, `history` | all | all |

`head` has no caller outside tests. Settle does not use the index; arrival has its own reader.

## Why the horizon stays at 400 days

The stored journals span 33 days, so any horizon above that reads the same today: shortening buys nothing now. Later a shorter one would break `guardJournalV1` (read from the code): `received` would answer `false` for another machine's old content, which is then held as an own edit; `named` would answer `never` for an old file, which is then, if git does not track it, a new file whose set waits for `new-file-not-sent` until a journal names it.

## Lines needed elsewhere (not in the stage)

### 1. `📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🛡️guard/🟦️.ts` (the fourth step of set-gate-3 changes this file)

Without this the guard still loads `typescript` into the resident process. In the `Promise.all` line:

- `{typescriptFactsV1}` becomes `{typescriptFactsApartV1}`
- its import `"…/🧩️missing-half/🔌️adapters/🟦️.ts"` becomes `"…/🧩️missing-half/🔌️adapters/🧒️apart/🟦️.ts"`
- `runGuardV1(context.root,typescriptFactsV1,` becomes `runGuardV1(context.root,typescriptFactsApartV1,`

### 2. `🧩️change-group/🔌️adapters/🟦️.ts` (set-gate-3)

```ts
const index=journalIndexV1(store,{horizonMs:CHANGE_GROUP_POLICY_V1.journalHorizonMilliseconds,keeps:path=>!path.startsWith(".git/")});
```

This is the safe filter once the compile gate is there. The narrower `keeps:path=>!excludedPathV1(path)` (the row "only what the guard can ask") is safe only for the guard without the compile gate: it would hide fixture and ticket scripts from the gate's importer search. The gate's `paths(0)` also builds several hundred thousand strings at each check.

### 3. `🧩️change-group/🛡️guard/🟦️.ts`: `state.parsed` keeps full texts

```ts
type ParsedV1={stamp:string;imports?:…;exports?:…};
const stampOf=(text:string):string=>`${text.length}:${Bun.hash(text)}`;
const at=(path:string,text:string):ParsedV1=>{const stamp=stampOf(text),known=cache.get(path);if(known?.stamp===stamp)return known;const fresh={stamp};cache.set(path,fresh);return fresh;};
```

and in `prime`: `cache.get(path)?.stamp===stampOf(text)` instead of `cache.get(path)?.text===text`. Entries are never removed; how much this holds in a running guard was not measured.

## Limits and open points

- The courier, when on, runs in the same process with its own index (about the "without `.git/`" row): two indexes. One shared index per store would save it.
- The settle part on the hub still loads `typescript` through `⚖️settle/🔬️parser`; workers do not run it.
- The child costs the parser's memory (about the "parser in the process" row) while it lives, at most 15 s after the last question.
- A first parse of many files is slower by one file round trip per question; with the hub this loaded, 534 files took 23 s apart and 24 s in process.
- Linux and Windows: not run. The child uses files and its input pipe only; the guard itself does not run on Linux yet.
- Type check of the stage: not run (see Tests).
- RSS varies by some 30 MB between runs on this machine.

## Tests (measured)

Each file alone, from a linked copy of the stage (live's files linked, the stage's copied over, the lost-lines and courier tests copied too so that they import the stage), through `bounded.py` with writes to live and the store refused, `nice -n 19`.

| Test file | Result | Exit |
|---|---|---|
| `📇️journal-index/🧪️tests/🟦️.test.ts` (runs `🐍️.py`) | 9 pass | 0 |
| `🧩️missing-half/🔌️adapters/🧒️apart/🧪️tests/🟦️.test.ts` | 5 pass | 0 |
| `📮️courier/🧪️tests/🟦️.test.ts` | 125 pass | 0 |
| `📮️courier/🧪️tests/📴️off.test.ts` | 8 pass | 0 |
| `🪦️lost-lines/🧪️tests/🟦️.test.ts` | 7 pass | 0 |

The first run of the journal-index file failed 3 of 9 (exit 1): a mistake in the new tests (files older than the horizon of the fixed test clock), fixed in test and oracle.

Not run: the official `parallel-stage-test.sh` (queued for over an hour behind other runs, then stopped, so there is no `OFFICIAL` verdict), the new tests against live's text (red check), the guard, new-files, tool-gate, settle and missing-half tests, the type check, would-promote, Linux and Windows.

## Exact lines for `fourth-step-of-set-gate-3-stage`

Read in that stage's files at about 05:40. The parser child must be in the tree first (`guard-memory-stage`: `🧩️missing-half/🔌️adapters/🧒️apart/`), and `keeps` in the journal index (same stage). Without that stage these lines do not compile.

**1. `📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🛡️guard/🟦️.ts`**

Line 21, in the `Promise.all` line, two replacements:

```ts
{typescriptFactsV1}]
→ {typescriptFactsApartV1}]
import("../../../../../🤝️shared-worktree/🧩️missing-half/🔌️adapters/🟦️.ts")]);
→ import("../../../../../🤝️shared-worktree/🧩️missing-half/🔌️adapters/🧒️apart/🟦️.ts")]);
```

Line 24:

```ts
  await runGuardV1(context.root,typescriptFactsApartV1,context.signal,say,journal,tools);
```

**2. `🧩️change-group/🔌️adapters/🟦️.ts`, line 118** (no new import):

```ts
 const index=journalIndexV1(store,{horizonMs:CHANGE_GROUP_POLICY_V1.journalHorizonMilliseconds,keeps:path=>!path.startsWith(".git/")});
```

**3. `🧩️change-group/🛡️guard/🟦️.ts`** (independent of the other two)

Line 90, replaced by two lines:

```ts
type ParsedV1={stamp:string;imports?:ReturnType<SourceFactsV1["imports"]>;exports?:ReturnType<SourceFactsV1["exports"]>};
const stampOf=(text:string):string=>`${text.length}:${Bun.hash(text)}`;
```

Line 94:

```ts
 const at=(path:string,text:string):ParsedV1=>{const stamp=stampOf(text),known=cache.get(path);if(known?.stamp===stamp)return known;const fresh={stamp};cache.set(path,fresh);return fresh;};
```

Line 99:

```ts
   if(text===undefined||cache.get(path)?.stamp===stampOf(text)&&cache.get(path)!.imports!==undefined)continue;
```

Not tried: line 3 was neither run nor type-checked.
