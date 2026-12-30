# Browser engines of the procedural site (site agent, 24 Dec 22:1x)

For the BUILD agent. No project graph: the root route runs each engine's own producer script, which compiles the owned source capture and publishes to the products cache.

## Commands (repo root)

Trial (copy, channel 26):

```sh
SEMIO_OWNED_SOURCE_SNAPSHOT=/Users/ueli/.l/3f08/c/194f6609cf16 SEMIO_BUILD_MODE=prototype repo ./📜️script.ts site procedural engine flow surface editor node-graph
```

Release (release27, channel 27):

```sh
SEMIO_OWNED_SOURCE_SNAPSHOT=/Users/ueli/.l/3f08/c/f58975f9e9af SEMIO_BUILD_MODE=prototype repo ./📜️script.ts site procedural engine flow surface editor node-graph
```

One engine at a time works too (`… engine flow`). Both releases of the engines go to the same cache paths, so build the channel you are about to bundle.

## Memory

The route is admitted with 768 MB; Cargo reserves per compile job on top. The peak of an engine build was not measured. Run it with nothing else linking. The probe used `-j4`.

## Probe (not a build)

`… engine flow` against `194f6609cf16` was stopped on purpose after 75 s: admitted, scheduler helper built, Cargo compiling. No engine output was produced by the site agent.

## Are the staged engines of 20 December valid for 194f6609cf16?

- surface (`c31d3002`): **no**. The capture declares `holdsRasterImageKey`, `releaseRasterImageKey` and `shareRasterImageKey`, which the staged `.d.ts` lacks.
- editor (`901f7777`), node graph (`0eac234e`): every exported name of the capture is present. Signatures and behaviour were not compared, and file times in the capture say nothing about age. Rebuild them with the others.
- flow_core: not staged at all.
