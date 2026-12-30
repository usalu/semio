# 🪟️ A type check that reads declarations, not 4,000 sources

One page for the decision, 30 December. Measured today on the hub unless marked. Scripts in this folder: `import-knot.py`, `import-knot-cuts.py`, `declarations-per-file.mjs`, `declarations-order.mjs`, `declarations-view.mjs`, `declarations-view-check.sh`.

## 1. What holds the knot together

- One circle of 423 files; every file in it loads about 3,800. 3,608 files load the circle.
- 1,011 of 4,069 library and process sources load more than 1,000 files; the median is 167.
- Cutting single imports helps at first (best: `🌱️birth/🎟️mcp.ts` -> `🛠️dev/🌱️birth`, 1,005 -> 819 files above 2,500), then hardly: six cuts leave 733. The circle is held in many places. **Cutting alone is not enough.**

## 2. The idea

For every unchanged file the compiler reads its declarations: what it exports, with types, without the code. Then most imports disappear, because only the code needed them.
`ts.transpileDeclaration` makes that text from ONE file, without reading any import. So the text depends on that file's bytes, the compiler version and the options, on nothing else.

| Files loaded by one source | median | 90 % below | highest | above 1,000 |
|---|---|---|---|---|
| today | 167 | 3,812 | 4,928 | 1,011 |
| six cuts | 135 | 3,725 | 4,867 | 804 |
| declarations, files with open exports as source | 37 | 1,721 | 2,294 | 376 |
| the same, 50 most imported files mended (137 exports) | 21 | 432 | 2,142 | 267 |
| 200 files mended (554 exports) | 17 | 292 | 1,792 | 23 |
| 400 files mended (1,114 exports) | 16 | 191 | 980 | 0 |
| all mended (1,154 files, 2,859 exports) | 15 | 135 | 641 | 0 |

"Open" is an export without a written type; the list, most imported first, is `open-exports-2026-12-30.tsv`.
Making all declarations once: 10,856 sources, 77 s, peak 361 MB, 11.3 MB of text.

## 3. One example, checked for real

The changed file of `disk-stop-teaches-the-need-stage` (`🚦️ready/🟦️.ts`, 330 KB, live since 11:40), checked by itself with 7.0.2:

| Way | Files loaded | Peak | Compiler time | Errors shown |
|---|---|---|---|---|
| sources, as today | about 4,320 (counted, never run through here) | ended at 1,000 to 1,460 MB in like cases | - | - |
| declarations, 132 files with open exports read as source | 2,051 and more | **ended at 1,461 of 1,300 MB** | - | none, no verdict |
| declarations everywhere, open exports as `any` | **608** | **191 MB** | **0.65 s** | 4 different lines, all from `any` |

- The last row shows the size of a check after the open exports are written. It is **not** a verdict: `any` makes false reds (these 4) and can hide real errors.
- **So the open exports decide.** With open files as source the example still does not fit. This corrects the hope of the table above for the row "files with open exports as source".
- Making the view took a few seconds of one process and about 350 files; the time was not measured by itself.

## 4. How it is safe

- **Named by content:** sha256 of the source bytes, the version of the maker, the options. A changed file has another name, so an old text can never answer for it. The remote cache can carry the texts; a machine without them makes them itself in seconds.
- **Never a wrong green:** a file with an open export is read as source, not as `any`. The changed files and the files that import them are always read as source.
- **What it cannot see (inferred):** an error inside an unchanged file that nobody changed and that imports nothing changed. The check does not look there today either.
- **To prove before use:** the same verdict as the present check on a set of stages, green and red ones, on a machine with room; and a large check at night as a second oracle.

## 5. The open exports without touching a source

Written types would be the simplest way, but 186 of the 200 most imported open files are in the sync's code digest (measured), so every one of them would wait for the user. There is a way without them:

- An open file gets its declarations from the compiler itself: the file as source, everything it imports as finished declarations. That is a small check like the example, and its text has the exact inferred types, no `any`.
- So the texts are made one level after the other. Measured on the import graph: 1,154 open files, **24 levels** (298 files in the first, 3 to 148 in the others). 83 of them lie in 17 circles; a circle is compiled together, the largest has 48 files, 27 of them open.
- Name of such a text: the bytes of the file, plus the names of the texts it reads, plus compiler and options. If something below changes its types, the name changes; if only code changes, it does not, and everything above stays valid.
- Cost (estimated, not measured): the first time some dozens of small compiler runs; afterwards only what a change reaches.

**Not shown yet:** that 7.0.2 writes these declarations from such a view, that the largest circle fits into the small booking, and that every inferred type can be written down at all (the compiler refuses some, error TS4023 and its like; such a file would stay a source).

## 6. Steps, in this order

1. Prove it on the example: make the texts of the 132 open files below `🚦️ready/🟦️.ts` in levels, check it, compare the verdict with a full check, green and with a planted error. Stop here if it fails.
2. The maker of the texts, named by content, kept in the local store; the remote cache later.
3. `repo stage typecheck` and the landing gate read the view, at first beside the present check, with both verdicts recorded.
4. The importers of a changed file in small parts.
No source, no file of the sync digest and none of the native `repo` changes in any of these steps.

**Open:** 7.0.2 has no call for the text of one file that I know of; that part comes from 5.9.3 (`transpileDeclaration`), so both versions stay for now.

## 7. Recommendation

Do it, beginning with step 1, which decides everything. Do not cut the knot for this purpose: six cuts bring little. Until then the large stages land with "types owed", and one large check on a machine with room covers them together.

## Step 1 (stopped: the view hides an error)

Probes in the session scratchpad `typecheck-native/declarations/probe1..3`, small fixtures, 7.0.2 and 5.9.3.

**Measured**
- Point 1: 7.0.2 writes the declarations of an open file over a view (`--declaration --emitDeclarationOnly`), byte-identical to what it writes from the sources and to 5.9.3 (inferred generic, enum and const enum, overload, private and protected members, `declare global` below, JSON type, `satisfies`, `Object.freeze`, async generic, subclass).
- Declaration text stored under the same `.ts` name is checked as implementation code: `export default function main(): Kind;` gives TS2391 in both (false red). Stored as `x.d.ts` with no `x.ts` beside it, `./x.ts` resolves to it and passes.
- **Hidden error:** `augment.ts` declares `var semioMode:number` globally; `middle.ts` imports it for its code only; `changed.ts` imports `middle.ts` and declares `var semioMode:string`. Sources: TS2403. View: no error, both compilers.
- False red from the same cause: a use of a globally augmented member reached only through a code import is TS2339 in the view, clean from sources.
- 9 of 10,860 library, process and shared-worktree sources contain `declare global`, `declare module` or `/// <reference>`.

**The fixture** (`probe3`; compiler options: `strict`, `noEmit`, `target`/`module` ESNext, `moduleResolution` bundler, `allowImportingTsExtensions`, `skipLibCheck`, `types: []`; `files`: `changed.ts` only):

```ts
// augment.ts
declare global{var semioMode:number}
export function install():void{globalThis.semioMode=1;}
// middle.ts
import {install} from "./augment.ts";
export function ready():number{install();return 1;}
// changed.ts
import {ready} from "./middle.ts";
declare global{var semioMode:string}
export const used:number=ready();
```

View: `augment.d.ts` and `middle.d.ts` from `ts.transpileDeclaration`, `changed.ts` as source. `middle.d.ts` is `export declare function ready(): number;` with no import left, so `augment.d.ts` is never loaded. A conflict between two globals shows only when both files are loaded. Do not take "the check of the view passed" as proof of anything before every file that acts without being named is in the view.

**Inferred:** a view that also loads every augmenting or referencing file of the source import closure (and of packages reached only by code imports) would close this case. Not tried.

**Not run:** points 2 to 6.

### Second attempt: ended (30 December, 13:2x)

`search.mjs` and `cases.json` in the session scratchpad `typecheck-native/declarations/`: planted errors, sources against the raw view and against the view with every acting file of the source closure loaded (found by `ts.createSourceFile` and `ts.preProcessFile` of each file), 7.0.2 and 5.9.3.

**Measured** (11 of the cases ran; the run broke off at `paths mapping` through a fault of the script):

| Way of acting | raw view | with acting files |
|---|---|---|
| two globals in conflict (`var`) | hidden | **still hidden** |
| global member used | false red | same |
| relative module augmentation | hidden | same |
| ambient module declared | false red | same |
| triple-slash reference in a code-only file | false red | same |
| script file without import or export | hidden | same |
| side-effect import of an augmenting file | same | same |
| ambient `.d.ts` named by the configuration | same | same |
| `export as namespace` | hidden | same |
| `const enum` of an unchanged file | false red (TS2748) | false red |
| JSON import | same | same |

The repaired view still hides the first case: `augment.d.ts` is loaded, but it comes after `changed.ts`, so the conflict is reported at its declaration, and `skipLibCheck` silences errors inside declaration files (exit 0, no output). From sources the order puts the report on `changed.ts`.

**The way is ended as a proof. What may remain: a fast first look that can only say "error found" or "not complete", never "passed" (and an "error found" must be confirmed from sources, because the view also makes false reds).**

### What a next attempt would have to answer first

1. All cases green, not only the 11 that ran: the eleven above, then `paths` mapping, class augmentation with private members, a global file named only by the configuration, an enum member from another enum, `unique symbol` and `as const` through a re-export, overloads and a generic through two files, and a change that breaks a checked importer.
2. The list of ways to act unnamed: global declarations (`declare global`), module augmentation (relative and package), ambient modules, files without import or export, `/// <reference>` of every form, ambient `.d.ts` named by the configuration, `export as namespace`, packages in `node_modules` reached only by code imports, `types` and `typeRoots`, `paths`, JSON; and workspace packages, which a view that links `node_modules` resolves to the live sources instead of the view (read, not tried).
3. Which of them the compiler reports only at the second declaration, so that the program order decides where the error lands. Seen: two globals in conflict. Inferred as the same kind: interface merges, module augmentations and script files that conflict.
4. What checking declaration files too would cost (`skipLibCheck` off in the view): not measured; it also checks every library and package declaration, and the present check does not do that, so its verdicts would differ for that reason alone.
