ready to land: /Users/ueli/semio-wave-sp/1203/H480c/stage

# H480c: restage of H480b (edit-to-preview benchmark, rebuild fan-out), refused in batch B170558

Queued as `H480c /Users/ueli/semio-wave-sp/1203/H480c/stage U1c` (U1c already landed). No `after` named H480b.

## Causes of the red (both live drift, none in the stage's design)
1. Preview tests (2): the profile documents changed shape. The live profile reader (`⏱️profile/📐️timeline`) only accepts `{version,unit:"ms",pid,timeOrigin,rows:[{id,depth,phase,start,duration}]}`; the stage still read `rows[].self`, so every phase was 0. Fix: `previewObserveV1` now uses `profileProcessLinesV1` and `projectPhaseTimeV1` (each covered instant is owned once, like the latency report), the Python oracle `🐍️.py` implements the same interval ownership independently, the corpus `🔣️.json` and the test helper use real documents, and two new cases cover nested phases and a later process owning an overlap.
2. Bench tests (4 of 6 failing in the batch; all 6 failed on the live tree too): the stand-in CLI `🎭️stub/🟦️.ts` assumed `--repo <root>` precedes the arguments, but `run`/`graph` now go through `bootstrapRepoCommandV1`, which passes no `--repo`; the stub exited 2. Fix: the stub takes the arguments after `--repo <root>` when present, else after the script.

The rest of the refused batch (test-file routing, running-budget, route tables, typecheck TS2769 in `host-capacity/🎫️gate/📖️status`) are not in this stage's files.

## Rebase
Merged on the live `⌨️command/🟦️.ts` (router) and bench `🧪️tests/🟦️.ts` (3-way, no conflicts), bases rewritten in `stage.json`. Stage files: preview and fanout modules, router, bench tests, stub, queries test.

## Proof (nice 10, one overlay `boot-H480c`, deleted afterwards)
- bun test: preview 8, fanout 6, bench 49 = 63 pass, 0 fail (before: 6 fail on the bench file, 2 in preview).
- Stage typecheck of all 12 stage .ts files: passed (14 errors elsewhere not counted).
