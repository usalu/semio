# Can the launch reuse the describe's build? (23 December 2026)

By reading the code, the build image and the launch logs of 22 December; nothing was run. This replaces the first version, which wrongly said that no command prepares the browser modules from a chosen cut.

## Short answer

Yes, with the route the launch agent found:

1. `components describe stdio stdio-pdf --profile prototype --facet browser --snapshot-root ~/.l/3f08/c/68730fa55cce`
2. a launch on the live tree **without** `--source-cut`

## Why it works

- The same packages, profile and cut give the same pass, generated workspace path and lane (`p7b7e9d`), so the compiled units should be reused.
- Without a prepared cut, the browser stage publishes into the live module folder (`builtPluginModulesRootIn(workspace, mode)`), which a live launch reads.
- The three PDF parts are chosen only with a prepared cut. Without one it is the single `semio-hub-stdio-pdf-component`.

## What the launch checks before it accepts a module

For each component it needs at start:

1. The module folder, its bridge file and the `.semio-artifact.json` marker exist, and its descriptor names the right plugin.
2. The receipt and `🧾️sources.json` exist and belong together.
3. **Every file listed in `🧾️sources.json` has the same content in the live tree.** One different file makes the module "stale", and the launch then takes a new cut and compiles that component again.

State at 19:01, all files of `🧰️framework`, `✏️s` and `🌎️hub` in the cut against the live tree: four differ, all in the build tooling (`💾️storage-gate`, my fix and its tests). Files of equal size and older than 16:00 were taken as equal. In the compiler's dependency files in the lane, neither the storage gate nor the two committed descriptors appear, so I expect the new descriptors not to make the modules stale.

Therefore:

- **Nobody may change a Rust or data source of the two components until the editor is served.** That includes the waiting patches.
- Way out if a source did change: `SEMIO_DEV_STALE_COMPONENT_POLICY=serve` accepts stale modules, except when files of the host-guest contract (`🎭️actor`, `🧵️job`, `🔌️plugin/🖥️host`) changed. Not tried.
- `launch-pdf-held.sh` and `launch-pdf-cut.sh` always pass `--source-cut`. They need a variant without it.

## Not covered by the reuse

- The launch still prepares the renderer, browser support and session. I have not checked how much of that has to be compiled.
- The first `--facet browser` run executes transpile and probe for real. Their duration is unknown.

## Content key

`transpile` is keyed by the stripped wasm, module name, transpiler, import maps and the stage's own sources, without a path. The store is shared by all cuts (`…/m/components/stages`). A launch from another path would hit only with byte-identical wasm of the same component; whether two cuts give that is not verified. The route above does not depend on it.

## Space in the build image

| | |
|---|---|
| Free at 19:00 | 5.1 GiB |
| Stored transpile result, stdio | 238 MB |
| Stored results of the three PDF parts together | 479 MB |

- Estimate for the browser run: about 0.7 GB in the store and about the same again as a working copy, so 1.5 to 2 GB.
- The storage gate also wants 2 GiB to stay free, plus the predicted growth of the pass that is not credited. For describe8 that was about 1.5 GB.
- With 5 GiB free it should fit. Below about 3.5 GiB I expect the gate to refuse the pass. Check after the describe.

## The cut route (`--source-cut`)

- It cannot use the describe's build: the cut holds the old descriptors (channel 25), it builds `stdio` and three PDF parts, and it uses another workspace path and lane.
- A retry on the launch's own cut reuses everything: on `ea61fa7cfa0d` 1,400 and 866 units were reused, none compiled; the passes took 205 s and 770 s.

## The stable path

It costs one more full build. My design (`<lane>/w`) would also not link different lanes. Not before the launch.
