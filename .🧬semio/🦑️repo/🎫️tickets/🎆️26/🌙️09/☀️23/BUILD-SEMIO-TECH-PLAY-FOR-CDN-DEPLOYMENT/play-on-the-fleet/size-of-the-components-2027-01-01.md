# ⚖️ How large the finished components are (1 January 2027)

Source of 31 December, 17:00:53, official release profile (opt-level s, no LTO, symbols stripped), target wasm32-wasip2. The files are straight from the compiler, before play's own passes (transpile, `wasm-opt -Oz`).

| Component | Mac | Bytes | How known |
|---|---|---|---|
| stdio-media | g1-m22 | 137,308,052 | read by remote-exec from the job's report, file not here |
| stdio-video | g1-m10 | 138,703,968 | file here |
| stdio-binary | g1-m07 | 194,183,004 | file here |

**Inside stdio-binary** (`wasm-sections.py`): 183.3 MB of code in 477,555 functions, 9.6 MB of data, no names, no debug sections. 69,404 functions are exact copies of another one, but they make only 9.3 MB. The largest function has 95 KB, so no single one is to blame; half of the code lies in 26,703 functions. After gzip 25.0 MB.

## What follows (corrected at 00:09; the first version, minutes before, was wrong in three points)

Wrong were: that the limit of 100 MB per file rules these files out, that the raw sum of 11 GB is what counts, and that no release has ever held plug-ins.

- **Plug-ins are published in a site of their own,** `modules.assets.semio-tech.com`, compressed according to the stage `play-plugins-lie-in-a-release-folder-stage`. So the compressed size counts. stdio-video: 138.7 MB raw, 19.1 MB with gzip. stdio-binary: 194.2 and 25.0.
- **File limit (100 MB): no obstacle** for these three, neither compressed nor probably for the large ones; CAD was shipped on 28 December with 341 MB raw as 52 MB in three parts.
- **Site limit (1 GB, `📏️rules/🔣️.json`): still an obstacle, but a much nearer one.** 83 components at 19 to 25 MB make 1.6 to 2.1 GB (computed from two of the smaller ones; the large ones will be above, the extensions perhaps below). That is before `wasm-opt -Oz`, which will take something off; how much is not measured.
- **The components have grown about twelvefold.** The release of October holds 60 of them with 682 MB raw, 11.4 MB in the mean, the largest 42 MB (norm, stdio with everything in it). Those are files after all steps, the new ones before `wasm-opt`, so the factor is an upper bound. My estimate of 290 MB for a compressed release was made from the October sizes and does not hold any more.
- **The common part, inferred:** stdio-media and stdio-video differ by 1.4 MB raw, so about 135 MB seem to be the same framework and plug-in SDK in each. Not compared function by function.

## More sizes, 01:38 (raw, and after gzip)

| Component | Raw MB | gzip MB |
|---|---|---|
| stdio-documents | 213.6 | 27.5 |
| stdio-text | **308.6** | 47.8 |
| nest | 239.0 | 31.9 |
| mathematical | **305.8** | not measured (size from the job's report, remote-exec) |

**stdio-text and mathematical are above a limit of the repo:** `wasm-opt` refuses a core of more than 268,435,456 bytes (`🪶️wasm-opt/🧬️schema/🔣️.json`, `maximumOptimizedCoreBytes`), so play's own pass would fail for them. CAD had the same on 28 December and was shipped without the step. So the limit has to be raised, or such a component must become smaller, before the release. Later sizes stand in `finished-pieces.jsonl`; pieces with describing return no .wasm and therefore no size.

## `wasm-opt` on a Mac: not measured yet (00:30)

`optimize-on-a-mac.ts` sends play's own step to a lent Mac. The tiny file went through (g1-m22, 0.3 s, 13,311 to 11,129 bytes). stdio-video (core of 138.6 MB) failed twice on the way in: once at the repo's limit of 120 s for a command's upload, once with 15 minutes because the hub's store did not answer in time. Stopped, because the proof of the macro repair needs the same store. play's own passes send every core this way, so this has to be cured before the release; reported to `remote-exec`.

## What is to be found out next, in this order

1. `wasm-opt -Oz` with play's own arguments on stdio-video, on a Mac, not on the hub: size raw and compressed, minutes, memory.
2. Which crates the 135 MB come from, and what made them grow since October. The files carry no names, so this needs one build with names.
3. Then a decision, if the sum stays above 1 GB: a smaller SDK, the common part once for all components, two module sites, or fewer plug-ins in the first release.
