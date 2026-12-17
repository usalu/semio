# Repo rebuild, snapshot churn and the draw test target (2026-12-15)

## Rebuild commands

`~/.local/bin/repo` is only a launcher. It dispatches to a generation under `~/.local/share/semio/repo/g/<hash>/repo`, selected by `current.json`. The generation is built by the `repo-mcp` project (`🔌️mcp/🔨️build/📦️release`: frozen checkout of the source, release Cargo build, publication as a green generation).

- Command: `repo run repo-mcp:install` (targets `build` then `install`, defined in `🔌️mcp/📋️project.json`; `repo tools setup` only provisions the pinned Nx, Bazel and toolchains and does not build `repo`).
- The native snapshot helpers (batch copy, inventory) are modes of the same binary (`repo --inventory-source-snapshot-v2`, the batch protocol of `batch-files.json`), so one rebuild covers both.
- Duration here: about 1 h wall clock (memory-starved host, 7 to 9 concurrent grants, load up to 44). Result: generation `486dc509…` (sha256 `9f13a07f…`) replaced `0c45e386…` (Dec 14, sha `5e0786df…`); `current.json` points to it.
- Side finding: while waiting, the setup log printed `another machine builds this output, waiting for its upload` about 56,000 times (about 230 lines per second). The claim loop of `fleetInstallAcquireV1` (`⚡️caching/🚀️bootstrap/🛰️fleet-fetch/📦️install/🟦️.ts`) re-enters at once when `await` answers `stored` but the manifest cannot be restored (the origin `g1-m01` is retired for writes). Not changed here (outside the goals): it needs a backoff or a local fallback after a stored-but-unrestorable answer.

## Goal 1: snapshot false churn

Native batch test (`SEMIO_NATIVE_COPY_TEST_REPO=<generation>/repo`, `repo tools exec --light bun -- test …/🪟️copy/🧪️tests/batch-files.test.ts`):

| binary | result |
|---|---|
| old generation `0c45e386…` | 4 pass, 2 fail (identity `…:978307200000000000:…` mtime-only instead of `max(mtime, ctime)`) |
| new generation `486dc509…` | 6 pass, 0 fail, 45 expects |

Real-tree captures (`🧪️ capture-twice-dec15.sh`: `repo typecheck --local -- <batch-files.test.ts>` twice):

| capture | churn | copied | time |
|---|---|---|---|
| before, old binary (`repo run repo-mcp:install`) | 109,079 of 185,943 files changed on the live tree while it ran; user report 109,187 | 109,079 | n/a |
| 1st, new binary | 108,810 kept changing (one time: the store held mtime-only identities from the old binary, 2 rounds) | 109,079 | 172.9 s |
| 2nd, new binary | none reported | 0 | 8.5 s |
| later run (`draw-js:test`) | none reported | 0 | 5 to 6 s |

The post-run check reported "The 2673 files this command used are unchanged on the live tree" for both typecheck runs. No remaining cause found: the first capture after the rebuild pays the one-time re-identification, every later capture copies 0 files.

## Goal 2: draw-js:test

Observed with the new binary, `repo run @semio-tech/draw-js:test`:

- Memory admission was not the failure. The plan ran under a 411 MB quiet reservation and grew to 2759 MB (1050 s later when the host was crowded, 1 s later when calm; once to 2048 MB with 1 of 8 jobs). The nested floor (`nestedPlanFloorMegabytes` 2048 in `🔣️policy.json`, applied in `scaleHostRequestV1` and capped by `maximumShareBasisPoints` of the memory above the floor, 6.5 GB here) is satisfiable by construction on a 16 GB host and is bounded by the host capacity, so the capacity code was left unchanged. A nested `repo capacity run --memory=1500 -- repo run …` also planned (graph slice granted 2263 MB of 4297 MB requested); it was only stopped by my 600 s timeout.
- Two real failures kept the target red:
  1. TypeScript: `SvgImportJob.visit` took the whole `Pending` union, including the `path` cursor work that `step` already routes elsewhere, giving 6 TS2339/TS18046 errors at lines 176 to 188. Fix: the parameter is `Exclude<Pending,{kind:"path"}>` in `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/📄️document/🟦️.ts`. Verified by `repo typecheck --local` (exit 0).
  2. Publication authority: `Draw publication authority for DrawingPlayApp: tool IDs differ (missing ["addLayer"])`. The route `addLayer` lives in its own constant `DRAWING_ADD_LAYER_TOOL_IDS` (`✏️editor/🧾️bounded-commands`) that the fixture did not list. Fix: added it to `toolIdsConstants` in `✏️s/🔌️plugins/🖍️draw/🧪️tests/🧫️fixtures/🧪️publication-authority/🔣️.json`; the gate itself (`🧪️publication-authority/🟦️.ts`) is the corpus test.
- Result: `repo run @semio-tech/draw-js:test` exit 0 ("Successfully ran target test for project @semio-tech/draw-js and 7 tasks it depends on", critical path 6 m 51 s).

## Files changed

- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/…/🎨️svg/🔖️1.1/✳️any/📄️document/🟦️.ts` (visit parameter type)
- `✏️s/🔌️plugins/🖍️draw/🧪️tests/🧫️fixtures/🧪️publication-authority/🔣️.json` (toolIdsConstants)
- ticket: `capture-twice-dec15.sh`, this file
