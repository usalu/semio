# 🧮️ Why a library type check loads 8,630 files

Inputs: `typecheck-library-landfix.{tsconfig.json,files.txt}` in the shared notes folder (run of stage-landfix on the hub, 2 changed files, 33 roots of which 19 tests, 10,510 MB peak, 186 s). Analysis from file lists and imports only; no compiler run.

## Cause
The land overlay links `🌎️hub` to the live checkout (`🏗️build/🚉️land/🔣️.json`, `overlay.links`). `🎛️commands/🛠️dev/🌱️birth/🟦️.ts` imports `🌎️hub/🚀️local-bootstrap/🏃️execution`. The compiler resolves the link to the live path, so the hub files' relative imports load the library a second time from the live checkout.

| Part of the program | Files | Source on disk |
| --- | ---: | ---: |
| repo files from the overlay | 4,023 | 40.1 MB |
| repo files from the live checkout | 3,777 | 38.2 MB |
| of those, also loaded from the overlay | 3,766 | |
| `node_modules` | 830 | 11.0 MB |
| unique paths | 4,864 | |

The `sidecar-lease` program (831 files, 590 MB) imports nothing from `🌎️hub` and has no duplicate.

**Verdict hole:** files under `🌎️hub` are checked against the live library, not the staged one. An error that a stage causes in a hub importer can pass. Seen in the fixture: with the live policy, `overlay/🌎️hub/use.ts` resolves to the live tree.

## What else contributes
- Every one of the 33 roots, even `📸️cut/🪟️overlay/📏️short`, reaches at least 3,771 of the repo files. No single file carries it: from that root the largest single gateway accounts for 607 files (`📸️cut/🟦️.ts`), then the framework barrel `🧰️framework/📦️packages/🟦️typescript/🟦️.ts` with 299, `⚡️caching/🚀️bootstrap/📜️script.ts` with 173. The largest import cycle has 382 files.
- Unique repo sources: 2,783 `.ts` (31.1 MB), 1,070 `.json` (9.3 MB, typed in full), 181 `.mts`/`.cts` (0.6 MB). Largest: generated icons `.ts` 0.70 MB, replica 0.42 MB, dependency storage 0.39 MB, operations catalog `.json` 0.27 MB; `lib.dom.d.ts` 1.87 MB.
- Memory per contributor was not measured.

## Change (staged, not landed)
`~/.local/share/semio/overlay-hub-stage`: `🌎️hub` moves from `overlay.links` to `overlay.roots`, so it is cloned like `🧰️framework` (125 MB, copy-on-write where the file system can). New test `🪟️overlay/🧭️program/🧪️tests`: the overlay check of a staged error must give the diagnostics and program of the applied tree.

- Checked without a compiler (the fixture overlay built by the live code): live policy leaves `🌎️hub` a link that resolves to live; staged policy, warm over that linked overlay, makes a real folder, resolves inside the overlay and leaves the live files unchanged.
- **Not run:** the new test, `repo land check`, a type check of the fixed library program.
- Expected, not measured: about 4,864 files instead of 8,630. Memory should fall by a large part, probably not below what a 16 GB worker under load can admit; that needs one measuring run.
- A splitting of the library program was not pursued: the roots are one densely connected closure.

Script: `type-program-graph.py <files.txt> <tsconfig.json>` (run with `python3 -I`; reads the sources, resolves relative and workspace imports; reached 4,026 of 4,034 unique repo files of the real list).

## State at 07:30
- Merged by the cache session into `~/.local/share/semio/cache-hits/check-hub` (this stage, stage-landfix, overlaypin). Neither the new test nor a measurement ran; the hub went to the native build.
- **Measuring needs care:** `repo stage test` and, by reading the code, `repo land check` build their overlay with the live land policy (`ports.policy??readLandPolicyV1()`); a staged `overlay.roots`/`links` applies only once it is live. Measure after landing, or build the overlay with `landBuildOverlayV1(root,dir,changeset,{},readLandPolicyV1(<staged 🔣️.json>))`. The new test is not affected: inside a stage overlay it reads that overlay's policy.
- The doc string of `landBuildOverlayV1` says a staged policy is the policy of its own overlay; the code does so only for `overlay.inputs`. Follow-up, not changed here.
