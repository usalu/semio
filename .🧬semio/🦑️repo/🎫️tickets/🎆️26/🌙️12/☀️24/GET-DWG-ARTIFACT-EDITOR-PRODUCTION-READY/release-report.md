# 🚢️ DWG release lane (2026-12-24)

**Neither goal is reached.** No component or engine was compiled, no dev server ran, nothing was seen in a browser, `/private/tmp/dwg-site` does not exist.

## Why
1. A source cut at `/private/tmp/dwg-app` needs its own sealed graph. The graph asked for 2.3–3 GB of memory while the host had under 1 GB to give (waited 19 min).
2. When admitted it failed: `The "dependencies" cache image needs 27890 MiB but the host volume has only 12097 MiB free`. With 8 GB to keep free, the cut needs about 36 GB free. Host free: 13–17 GB.

The cut was removed again (two images it mounted were detached).

## Live changes
| Path | Content |
|---|---|
| `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🛠️cad/🧩️dwg-prototype/` | crate `semio-hub-stdio-cad-dwg-prototype-component`: DWG editors and viewers, identity `stdio-cad` (**never compiled**) |
| `🌎️hub/Cargo.toml`, `🌎️hub/Cargo.lock` | new member; lock entry written by hand |
| `…/🛠️cad/🧩️component/📦️packages/🦀️rust/Cargo.toml` | `devContribution` on the two DWG playground rows |
| `✏️s/🧑‍💻dev/🎭️variants/🖊️stdio-dwg/` | contribution, entry, vite config, EN/DE site declaration, icon, picture, three tests |
| `.claude/launch.json` | `dwg-react` (6244), `dwg-react-cut` (6245, needs the cut), `dwg-site` (8799) |

## Tests
`repo test-file` on the variant's three test files: 3 files, 7 cases passed. After that run the variant's vite config was replaced by the raster one (it supplies the format claims); the rerun waited more than 6 min for memory and was stopped, so **the route test has not run against the final config**.

## Ticket files
- `build-dwg-site.sh`: cut, DWG folder swap (`DWG_SOURCE`), overlay, relink, private launcher, graph, bundle, pack, check. Steps preflight, cut, overlay, relink and launcher ran successfully; graph failed; bundle, pack and check never ran.
- `site/`: `overlay.ts`, and `pack.ts`, `routes.js`, `boot.js`, `serve.ts`, `check.ts` taken from the raster ticket (pack reads the site declaration; the static-site build flag check is dropped because the live tree has no such flag).

## Findings for the next run
- A cut needs its own `repo` launcher: `bun …/🚀️launcher/📥️install/🟨️.mjs <cut>/.cache/launcher` builds one without touching the installed one. It first needs `node_modules` and its workspace links repointed into the cut (the `relink` step).
- The `stdio-cad` component depends on the `stdio` plugin (1,324 path crates against 665 for `stdio-cad`; 47 min in the XLSX ticket). The overlay drops that dependency in the cut; the DWG editor alone is about 565 crates. Whether it boots without `stdio` is **untested**.
- A release build admits no prototype substitution, so the overlay replaces the `stdio-cad` component in the cut.
- A DWG artifact from before today's edits is in `/private/tmp/l2n` (`DWG_SOURCE=/private/tmp/l2n`); `HEAD` is six months old.
- Storage without a server comes from `routes.js` (IndexedDB) and needs `S_DATA_DIR=/semio` in the build. Opening and saving a `.dwg` on the static site is **unverified**.
- `--packages` for the licence notice is a guess until a real bundle exists.

## Not done
Component and engine build, dev server, browser check, site build, size and leak check, generated catalog regeneration, `📋️build-owners.json` entry for the new crate.

## Next
Free at least 36 GB (or run on a bigger host) with 4 GB of memory spare, then:

    DWG_SOURCE=/private/tmp/l2n PROFILE=prototype ./build-dwg-site.sh      # proof with the earlier editor
    ./build-dwg-site.sh cut                                                 # final, live DWG artifact

For the final run delete `🗑️generated/build-dwg-site` first, so every step runs again.

## Update: the shared source cut (supersedes "Why" and "Next" for the dev server)

### Check of the new crate
`repo cargo --store=shared --configuration=prototype -- check -p semio-hub-stdio-cad-dwg-prototype-component --manifest-path "🌎️hub/Cargo.toml" --target wasm32-wasip2` (`CARGO_BUILD_JOBS=2`) ended **exit 2** before reaching the crate: `semio_s_artifact_stdio_dwg_exports_rust` was refused memory ("needs more memory than this machine carries"; grant growth cancelled after 120 s, beside three other checks). No compile error seen. The crate is still **never compiled**.
For the codec/edits lane: that unit's mutation derive (`…/🧬️mutations/🦀️.rs`) makes it non-offloadable until one local compile has recorded its inputs.

Route test against the final vite config: queued twice for more than 6 and 11 minutes, stopped, **not run**. Holders then: Claude 8.2 GB, fleet 3.9 GB, a raster build 2.8 GB, fseventsd 1.5 GB.

### What `--source-cut` captures
A copy-on-write copy of the live root entries (not `.git`, `.cache`, `.🧬semio`, teaching, `target`, generated plug-in folders; `node_modules` as links) into `~/.l/3f08/c/<digest>`, read-only. Estimate (`site/cut-estimate.ts`): 199,560 files, 1.94 GiB logical, longest path 244. It takes the live DWG folder as it is, half-finished edits included, so capture when the DWG crates compile. A retained cut is reused with `--source-cut=<digest>`.

### Images (all exist and are mounted; no new image expected)
| Image | Host allocation | Logical size | Free inside |
|---|---|---|---|
| `~/.l/3f08/x/p-16c1dec9` (compiler) | 8.1 GiB | 11.5 GiB | 6.6 GiB |
| `.cache/b/d` (dependencies) | 17.8 GiB | 27.2 GiB | 19 GiB |
| `.cache/b/p` (products) | 2.4 GiB | 24 GiB | 19 GiB |
| `.cache/b/l` (leases) | 10 MiB | 63 MiB | 58 MiB |

That a cut adopts the compiler image is read from the placement code and matches the image's write time after the check; it is not proven by a cut run.

### Command (dry: `sh -n` passes, never started)
`sh launch-dwg-cut.sh [digest]`, also the launch entry `dwg-react-cut` (port 6244). Do not set `SEMIO_MACHINE_STATE_DIRECTORY` (the PDF script's value does not exist here and would mount new images).

### It builds `stdio`, not only the DWG editor
The substitute component must keep the production contract, so `stdio-cad` still depends on the `stdio` plugin (1,324 path crates; DWG composition about 565). A release build admits no substitute, so a release bundle by the repository route builds `stdio` plus the full `stdio-cad`: **that is not a DWG-only site**. Decide before the build: (a) let a prototype declaration drop dependencies and admit it for release (framework change), or (b) accept `stdio` + `stdio-cad` for now.

### Expected cost of the dev server build (estimates, not measured here)
| | |
|---|---|
| Peak memory | 6–8 GB at the `stdio` link (raster, about 900 crates, linked at 4.5 GB) |
| Duration | 1.5–2 h cold on a free host (XLSX ticket: `stdio` 47 min, office component 13 min, publish 3 min), plus queueing |
| Compiler image | XLSX needed about 7 GB of target for `stdio` + office; 6.6 GiB is free inside: **may not fit** |
| Host disk | up to about 6 GiB (compiler image +3.4, products 1–2, cut under 0.5): from 18 GiB free down to about 12 |

## Update: declared variant components (supersedes "It builds `stdio`" and both command sections above)

### Can the DWG editor drop `stdio`?
No, not as `stdio-cad` alone: a hosted artifact kind must depend on its owner (`preflight_hosted`, `plugin-assembly.hosted-artifact-dependency`), and `schema_documents("stdio", …)` needs the same edge. The host then refuses a plugin whose dependency is missing. Nothing else comes from the `stdio` component: `.dwg` claims are generated from sources by the vite format-claims plugin, and the DWG declaration carries the kind, codecs and formats.
So the variant now replaces both plugins: `stdio` by a DWG-only owner with no apps (`🌎️hub/🧩️compositions/🗄️stdio/🧩️dwg-owner`, never compiled) and `stdio-cad` by the DWG composition with `dependencies: ["stdio"]`. XLSX declares its office component with `["stdio"]` (full `stdio`, unchanged). Lowpoly declares no component, so there was nothing to migrate.

### Framework change
`prototypeComponent` is gone. `components: {version, variants, apps, plugins: [{pluginId, componentPackageId, productionPackage, alternatePackage, manifest, outputName, dependencies}]}`. Source admission requires the alternate manifest's `depends-on` to equal `dependencies` and to be a subset of production's. The boot and full closures follow the declared edges. Selection, plan substitution, describe, browser completion and session projection no longer refuse `release`.
The hand-edited entries in `🔣️schema-catalog.json` / `📓️schema-catalog.md` still carry old hashes: regenerate the catalog.

### Not covered
- **Graph targets (`build-<variant>-react-*`) still build production components.** The declaration is honoured on the source-cut path only.
- **A static bundle cannot come from a source cut:** the vite config refuses a cut outside `serve`. `build-dwg-site.sh` therefore still copies (from a retained cut with `SOURCE_CUT`) and writes the declared components over the production ones (`site/overlay.ts`), then writes the descriptors (`components describe`). It still needs 36 GB free. The `describe` and later steps have never run.
- A release source-cut server has never run. No cargo, no server, no site build in this round. The `Cargo.lock` entry is by hand.

### Commands
    sh launch-dwg-cut.sh                              # prototype dev server, port 6244; DRY_RUN=1 prints it
    SOURCE_CUT=<digest of that run> bash build-dwg-site.sh   # delete 🗑️generated/build-dwg-site first; DRY_RUN=1 checks the overlay

### Expected cost (estimates, nothing measured)
| | dev server | site |
|---|---|---|
| Peak memory | 4–6 GB | 6 GB |
| Disk added | 3–5 GiB (script wants 16 GiB free) | ≥ 36 GiB free required |
| Cold duration plus queueing | 40–80 min | 1.5–2 h |

### Building from the frozen copy (the live framework does not compile: `ToolRunRetargetableJob`)
Copy from the live tree into `/private/tmp/dwg-src` (not applied by me):
1. `✏️s/🧑‍💻dev/🎭️variants/🖊️stdio-dwg/` (whole folder, missing there)
2. `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🛠️cad/🧩️component/📦️packages/🦀️rust/Cargo.toml` (its DWG rows there lack `devContribution`)

Then `repo <this ticket>/site/overlay.ts /private/tmp/dwg-src` (its `--check` passed against the copy). It reads the declaration and the DWG sources from the live tree, writes them over the copy's `semio-hub-stdio-component` and `semio-hub-stdio-cad-component`, and drops `components` from the copy's contribution, so the copy's older framework reader accepts it. Build those two packages (`--target wasm32-wasip2`, no `--locked`: the lock changes), then engines, fonts, bundle and pack as the raster route does.

### Tests (`repo test-file`)
| Result | Files |
|---|---|
| passed | variant-components (14), DWG selection (5), XLSX selection (5, once over its 420 s deadline under memory pressure), completion-group, factory-consumer, retained-browser, factory-stage, sourcing-activation, held-policy |
| failed, fixed, **not rerun** | prototype-completion (old port name), group-routing (old source assertion) |
| failed, not this change | playground `📸️prepared` test: 13 of 14 `readmitPlaygroundClosureV1 is not defined` (the test lacks a binding for that import; my renamed bindings there are therefore unproven) |
| not run | discovery, component-stage and model prototype tests, dev contribution test, component-graph, DWG site test. Blocked by a missing playbook-flow `Cargo.toml` in the workspace, then stopped for the compile's memory |

No test-file run of mine is running; none will be started.
