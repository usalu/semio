# Lane Test Sandbox Root

## Symptom

`repo test-file .../🏗️build/📥️source/🔏️closure/🧪️tests/📥️stream/🟦️.ts` failed two tests from a lane under
`~/.lv/o/3f08/s/repo-N/`: `Closed authorizer relative source path required: "../../../../../Documents/semio/.cache/test-sandbox/rXXXXXX/.cache/b/o/m/tests/…/entry.ts"`.

## Where the sandbox root is chosen

`privateRepositoryParentsV1` in `🧪️testing/🧫️private-repository/📥️invocation/🟦️.ts`:
`machinePathV1(frozenOriginOfV1(checkout,process.env)??checkout,".cache","test-sandbox")`. In a lane it names the
original checkout's `.cache/test-sandbox`. The failing test captured with `root=process.cwd()` (the lane) an entry that
lived in the test-artifact partition of that private repository (an image mounted below the original), so the
authorizer correctly refused a path that leaves its root.

## Experiments (all from lanes, measured)

1. Sandbox derived from the running root only (`<lane>/.cache/test-sandbox`): capture works, but
   - `ownedWorkspaceOfV1` maps every workspace below the snapshot root to the original, so the private repository
     reached the original's live store and the fence refused it ("A test reached the live repository store");
     teaching the law that `<root>/.cache/test-sandbox/*` is owned as itself fixed that layer, and
   - the next layer refused for good: `~/.lv` is mounted `noowners` (`mount`: `apfs, local, nodev, nosuid, journaled,
     noowners, nobrowse`), and `requireNativeImageHostOwnersV1` refuses to attach a private repository image on it
     (`native-build.storage.native-image-cannot-attach-on-the-volume`, mount point `/Users/ueli/.lv`).
   A lane-local or lane-volume sandbox therefore cannot host a private repository on this machine. Reverted fully.
2. Authorizer accepting a declared sandbox root: weakens a closed law (captures would cross roots and the digest
   would depend on a path outside the capture); rejected.

## Decision

- Image-bearing private repositories stay at the machine root of the running checkout (its own sandbox when it is the
  original, the original's when it is a lane), the one place that is guaranteed to be on an owners volume and that the
  lane's `.cache` mirrors anyway. Docstring of `privateRepositoryParentsV1` now says why.
- A capture rooted at the running checkout must contain its fixtures: the facade test keeps its plain-file fixture
  area in the running checkout's own scratch (`createScratchDirectoryV1("cf",{root})` = `<root>/.cache/scratch/…`,
  a real directory in a lane and in the original, no image needed) instead of the artifact partition of the private
  repository, and refuses an area outside the root with a clear message. Identical in original and lane.

## Tests

- Language-agnostic: `🔨️modules/🏃️process/🧹️scratch/🧪️tests/🧫️fixtures/🔣️.json` `captureRoots` and a scenario in
  `🥒️.feature`; implementation `🧪️tests/🟦️.ts`; independent Python oracle (`os.path.commonpath` of realpaths) says the
  scratch home and a fresh scratch directory lie strictly inside the capture root for the original and for lane-shaped
  roots (`o/3f08/s/repo-3`, `s/repo`).
- `repo test-file` stream suite: 23 pass, 0 fail (was 22 pass, 2 fail).
- Scratch suite 16 pass; frozen-origin suite 7 pass; sealed store, snapshot guard, portable CLI, admission closures pass.
- `🧫️private-repository/🧰️adoption/🧪️tests`: 2 failures (adopted SDK fence message; `@semio-tech/process` not found in
  `/private/tmp/sg/…`). Code paths untouched by this ticket; they depend on lane fence and short-scratch package
  resolution and are not caused by the sandbox choice.
