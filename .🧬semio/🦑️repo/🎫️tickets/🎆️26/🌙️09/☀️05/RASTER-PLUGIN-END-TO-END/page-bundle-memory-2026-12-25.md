# 🧮️ Why the page bundle could not start, and what to change

2026-12-25, about 03:00. From reading the build tree (`/private/tmp/p6/app`, l2n 02:46) and the log of the one successful bundle (run of 2026-12-24 21:54). Nothing was built or run.

## Numbers

| What | Value | Source |
|---|---|---|
| The only memory request of the whole run | 1,792 MB, label `command` | `[capacity]` lines of that log: exactly one request |
| What holds it | playground stage `generated` (about 40 to 60 s) | `…/🎮️playground/🧱️stages/🧬️schema/🔣️.json`, `grants.generated: 1792`; the log prints `[playground:stage:generated] still running` right after the admission |
| Request of Vite itself | none seen | no second `[capacity]` line; `buildViteArtifact` is called with `"vite:entry", 0` |
| Modules Vite transformed | 2,364, built in 25.3 s | log |
| Output folder | 331 MB | `du` |
| of it media and fonts under `🖼️assets` | 174 MB, 1,530 files; `🖼️images` 102 MB and `🌱️metabolism` 44 MB are demo media | packed site |
| of it the component core | 122 MB (optimised core of that run) | |
| of it JavaScript | 10.5 MB in 20 chunks, largest 6.9 MB | |
| in the 6.9 MB chunk | about 0.72 MB is metabolism SVG text, about 1 MB other long strings; plugin source text is not a large part | |

**The 4.9 GB peak is not confirmed by anything I have.** The one log did not record memory, and the run wrapped in `/usr/bin/time -l` was never admitted. Where that figure came from decides how much of this matters.

## (a) The 1,792 MB request

It is not Vite's. `T/site/launch.ts` asks for the capabilities of `dev playground raster react release`. For a playground request the repository first runs the stage `generated`, which only lists the generator targets a development page would have to run (`rootDevPlaygroundFreshCapabilitiesV1`). A release bundle over already staged artifacts runs none of them.

Its result is not sealed or cached: the stage writes a request and a result file into a fresh temporary folder each time. So reuse needs new code.

**Proposal A (launcher, small):** in `launch.ts`, request the capabilities of what the launcher really runs instead of a playground launch, so the stage does not run. Not tried: whether the distribution build then has every launch it needs; one run shows it.

**This must not end up as a way around the memory queue.** Without that stage Vite starts without any admission, because it asks for none. So together with A: measure Vite once (`/usr/bin/time -l` around the build) and let `vite:entry` declare that figure. The queue then guards the step that really needs the memory.

## (b) What is large in the run

- **Demo media.** The dev configuration uses `semioAssetsVitePlugin`, which serves and copies the whole asset root. The same module already has `semioReferencedAssetsVitePlugin`: "a build copies only the asset files the written bundle references".
  **Proposal B:** use it for the static site. It keeps about 130 MB or more out of the graph and the output, and replaces `site/prune-unused.py`. Limit: it finds only routes written in the output; paths composed at run time (the mesh catalog) must be declared. Effect on peak memory: not measured, probably small, since copied files are not module graph.
- **Source maps** are already off and the compressed-size report is off (`semioViteBuild`). `maxParallelFileOps: 4` is in `site-only.patch`, never measured.

## (c) Only what the site needs

- **Engines from the declaration:** `distribution-declared-engines-on-l2n.patch` (written, only its helper was run).
- **Other plugins' pages:** the bundle is one shell; 2,364 modules is its size. I found no switch that leaves out whole plugins' pages, and did not measure their share.

## Order I propose

1. Say where 4.9 GB was measured, or measure one bundle with `/usr/bin/time -l`.
2. A, with Vite declaring its measured need.
3. B.
4. The engines patch, then the owner rows for the unowned chunks.

Geometry can take B and the engines patch into l2n. A is in the ticket's launcher, not in the sources.
