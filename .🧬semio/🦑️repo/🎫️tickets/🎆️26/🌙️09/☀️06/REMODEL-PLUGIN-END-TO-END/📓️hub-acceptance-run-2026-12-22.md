# Hub acceptance run, 2026-12-22

Owner: the agent that took over from the preflight (`📓️hub-acceptance-preflight-2026-12-22.md`). Status at about 21:50: checked
without builds, nothing compiled, waiting for the coordinator's go. No tokens or capability contents were read.

## Artifacts that exist

| Artifact | State |
| --- | --- |
| `os-hub` executable | none found (`.cache`, `~/.l`, `~/.rb`, `~/Library/Caches/semio`, `✏️s`, `🌎️hub`) |
| guest components `semio_hub_{stdio,stdio_text,gis,space,remodel}_component.wasm` | none found in the same places |
| remodel release component | `components describe remodel --profile release --facet browser --snapshot-sources` still running (over 1 h); nothing staged yet |
| committed `🛂️.descriptor.semio` | all five refused: `trusted generation execution protocol is unsupported` |

The source expects app channel version 26. The committed descriptors are older (stdio, gis, space: Dec 20; stdio-text: Dec 20;
remodel: Dec 21). The Hub runs `trustedBootstrapPreflightDescriptorsV1` before anything else, so `dev hub` stops until all five
are described again, not only remodel as the preflight note assumed.

## Checked statically

| Check | Result |
| --- | --- |
| selection `stdio,stdio-text,gis,space,remodel` | resolves: `local-stdio-stdio-text-gis-space-remodel-open-v1` |
| selection rules over the JSON descriptors | pass |
| journey media inputs (images, jpeg, corrupt, video) | exist; the video has 45 frames and the sampling floor keeps all 45 |
| acceptance runner arguments of step 5 | accepted by `validateRemodelTwoHumanArgumentsV1` |
| `remodel-hub` playground in the generated registry | present |
| targets `generate`, `verify-catalog`, `browser-acceptance` | declared |
| targets `prepare-remodel-hub-react-prototype`, `dev-remodel-hub-react-prototype` | not verified: they are inferred, and `repo show project` has no sealed graph on this machine |
| test people | catalog, seeding function and the `os-hub credential set` verb agree; not executed |
| journey ids: panel tabs, `remodeling-media.*`, `remodeling-calibration.camera.*`, the five `remodeling-results.*` rows and their vertex and triangle text, window measures, modes, window kinds, tool run chords and state labels, framework export verbs | match the current source |
| today's timeline, tracks and results changes | the journey does not read the timeline or tracks panel; the results rows it reads are unchanged |

No repair was needed in the journey or the registry. This is a source reading; only the browser run proves it.

## What must be compiled

Times and sizes are guesses, except where marked measured. They assume one build at a time.

| # | Build | Time guess | Extra disk guess |
| --- | --- | --- | --- |
| 0 | remodel release component (already running for someone else; reuse, do not restart) | measured: over 1 h so far | already being spent |
| 1 | describe `stdio` release | 30-60 min | 3-6 GB |
| 2 | describe `stdio-text` release | 15-40 min | 1-4 GB |
| 3 | describe `gis` release | 20-50 min | 2-5 GB |
| 4 | describe `space` release | 20-50 min | 2-5 GB |
| 5 | `s-dev-composition:generate`, `:verify-catalog` | graph planning, 34 min failed once today | small |
| 6 | `os-hub` native (built by `dev hub`) | 20-45 min | 4-8 GB |
| 7 | trusted catalog materialization inside `dev hub`: rebuilds the five components from a source snapshot | 0 to 3 h, depending on cache reuse (not verified) | up to 15-25 GB without reuse |
| 8 | `prepare-remodel-hub-react-prototype` (`space` and `remodel` web modules) | 30-60 min | 3-6 GB |
| 9 | serve and browser acceptance | 15-40 min run time | small |

Describe command per plugin: `R run workspace:components --configuration=release -- describe <plugin> --profile release`.

## Risks to decide before the go

- Disk: 15 GB free. The ticket's native test target `🗑️generated/b` holds 16.0 GB (measured) and `~/.l/34f9` 2.3 GB. The
  guesses above do not fit without clearing `b` once nobody needs the test builds. Nothing was deleted.
- Descriptors are only valid for the framework state they were built from. Another app channel change after step 1 means
  describing again, so the framework should be held still from step 1 to step 9.
- Step 7 builds into `<dataRoot>/trusted-catalog/phase-work`, and with `--packages` the data root is private to the run, so a
  failed run may not resume its builds.

## Second pass: smallest list (read only, about 22:00)

Disk and freeze are decided: `🗑️generated/b` stays; the coordinator frees space elsewhere and announces the freeze before the
first describe. This section replaces the compile table above.

### Packages
| Package | Needed by | Verdict |
| --- | --- | --- |
| `space` | the `s` shell and Home of `remodel-hub` (closure `space,remodel`), space creation and sharing | needed |
| `remodel` | the document kind `3d.remodeling` | needed |
| `gis` | not by the journey. `dev hub` always runs `validateAndPublishTrustedStdioGisCandidate` on this path: a GIS cold-map law and a GIS Map probe document | needed by the Hub as written |
| `stdio` | not by the journey. Declared dependency of `gis` (`=0.1.0`) | needed only for `gis` |
| `stdio-text` | no dependency edge from `space`, `remodel` or `gis`; not named by the publication proofs | drop |

`--packages stdio,space,remodel` passes selection and its rules, but `dev hub` would fail after all builds with "trusted GIS
cold-map law requires the exact verified bundle owner". Use `--packages stdio,gis,space,remodel`.
Option (a hub TypeScript change, not made): run the GIS proofs only when `gis` is selected and give other selections a generic
candidate probe. Then `space,remodel` might do; whether `os-hub`'s bundle validation accepts a bundle without its two linked
packages is not verified.

### Build reuse
- The catalogue step does not take the components staged by describe. It calls `produceFreshComponentV1` with a `fresh`
  generation (own target and build directories, cleared per package); only its own earlier phase receipts are reused. Compile
  units can come back only through the local unit cache, which is path-neutral by design; a hit rate is not verified.
- Describe runs use the `warm` shared lane. a830 runs from `~/.rb/pg` with `--snapshot-sources`, snapshot
  `~/.l/34f9/c/5ebcd2c32b40`. One invocation with several plugin ids and `--snapshot-root` set to that snapshot builds
  `stdio gis space` from the same sources as `remodel`. If the copy is refreshed instead, the changed units compile again.
- A debug `os-hub` is not possible: `dev hub` is release only and refuses another `SEMIO_BUILD_MODE`. The catalogue also
  requires release components.

### Graph planning
- Blocker `g1-m02-283`: planning waits for host memory admission (3760 MB asked, about 820 MB free above the floor) and exits
  75 after 555 s. Blocker `g1-server-24`: planning costs 30-70 min per restart and 2-7 GB per slice. The sealed graph
  partition is missing on this machine, so read queries fail too.
- None of the steps below needs `repo run`. `components describe`, `dev hub` (issued "without graph planning") and
  `dev playground` run through the root `📜️script.ts`; the playground scripts already use them.
- The `prepare-` target only validates an activation; `dev playground … --serve-existing` replaces prepare and dev. That it
  serves `remodel-hub` from describe's browser modules without a separate activation is not verified. Fallback:
  `bun ./📜️script.ts activate remodel-hub react release` in `🧑‍💻dev/📦️packages/🟦️typescript`.
- `generate` is not needed: the catalogue was generated at 14:00 and contains `remodel-hub`.

### Shortest sequence
In `~/.rb/pg`, with the environment of `🐍️playground-component.sh` (`B` = managed Bun, `SEMIO_BUILD_MODE=release`):

1. `"$B" ./📜️script.ts components describe stdio gis space --profile release --facet browser --snapshot-root ~/.l/34f9/c/5ebcd2c32b40`
2. `"$B" ./📜️script.ts dev hub http://127.0.0.1:8787 --packages stdio,gis,space,remodel --test-people`
3. `S_HUB_URL=http://127.0.0.1:8787 "$B" ./📜️script.ts dev playground remodel-hub react release --serve-existing`
4. in `✏️s/🔌️plugins/📸️remodel/📦️packages/🟦️typescript`: `"$B" ./📜️script.ts browser-acceptance --hub http://127.0.0.1:8787
   --serve <origin> --locale en --kinds 3d.remodeling --journey edit --admin-capability <dataRoot>/admin-capability.json --out <T/🗑️generated/a1>`

Time guesses after the remodel component is staged: step 1 30-75 min; step 2 release `os-hub` 20-45 min, GIS law (native test
build) 10-30 min, catalogue 15-60 min with unit-cache hits and up to 3 h without; steps 3 and 4 20-45 min. Together about
1.5-4 h, longer without the cache. None of the four commands has been run.

### Snapshot versus live
a830's snapshot `5ebcd2c32b40` holds the two-person convergence fix, but live has moved on in the store crates (a requested
edit id in `🛰️history-lane-commands-and-outbound` and `🧩️atomic-ingest.rs`, a `references` field in the history schema and
backbone wire, `claim_document_identity`; all by others). Reusing the snapshot for `stdio gis space` compiles the most units
once and matches a830's `remodel`. Whether the Hub and the clients may differ in these later changes is not verified; if the
freeze refreshes `~/.rb/pg`, describe all four together (`stdio gis space remodel`), and step 1 becomes 45-100 min.

## Third pass: publish proofs per package, component reuse (supersedes the package list above)

### Publish proofs (done, TypeScript)
- `gis` declares `publishProof: "gis-map"` (`🌎️hub/🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🟦️.ts`); the publisher
  runs the proofs of the selected closure and reports the others as not applicable in en and de.
- `validateAndPublishTrustedStdioGisCandidate` is now `validateAndPublishTrustedCandidate`.
- Two `stdio` requirements removed (`trustedBootstrapVerifyGeneration`, `stageTrustedBootstrapCandidateCurrent`).
- The Hub binary needs no change: its `stdio`/`gis` closure fence applies only to the profile
  `local-stdio-stdio-text-gis-open-v1`, unlinked packages get an empty native-codec list, and inference stays off without a
  `s.gis.gismap` kind. Checked by reading and `🧭️bootstrap-selection/🧪️tests/🎓️publish-proofs/🧪️.test.ts` (5 pass); not run.
- The run now needs `--packages space,remodel`; step 1 describes `space` only. No GIS law build, no GIS component.

### Component reuse in the catalogue step (not done)
The catalogue consumes more than the component: the `model` facet of its own generation and the completed compiler
observations (packets, origin snapshot), from which the browser actor graph and provenance are derived. Describe leaves the
`browser` facet, and its receipt's `sourceTreeDigest` is computed after compiling, so no stage receipt answers "source digest,
profile, facet" before a build. Reuse needs a pre-build key, retained observations and re-binding in
`🧱️materialized-bundle`; well over an hour.

### Before the run
`dev hub` runs from `~/.rb/pg` and captures its own snapshot of it, so the changed Hub TypeScript has to be in `~/.rb/pg`.

## First `os-hub` build (22:08-22:21): refused before compiling
`sh 🐍️build-os-hub.sh` (1 job, nice 15) ran 781 s and compiled nothing. Source admission refused it at crate 729 of 1651:
`process.source.boundary-exceeded` for `semio-plugin-host-guest-runtime`, 262332 bytes against 262144 (188 over; `pg` and live
are identical there). `dev hub` would be refused the same way. The 922 crates after it were not checked. Free disk fell from
17 to 14-15 GB (source snapshot 2.2 GB in `~/.l/34f9`).

### Second `os-hub` start: stopped by the 14 GB floor
With the two shrunk crates, source admission passed all 1651 crates. The stop fired during the source snapshot copy that
follows (about 1.8 GB); 0 crates compiled. Free disk was 16 GB at the start and is 14 GB after. `/Volumes/SemioBuild`
(APFS volume in the same container) holds 32 GB; the source snapshot is in `~/.l/34f9`.

## One command for the run (2026-12-23)

`sh .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🐍️hub-acceptance-run.sh` (from the repo root, after the
browser component build has ended). `--check` only reads. `SEMIO_ACCEPTANCE_FROM=os-hub|hub` resumes, `SEMIO_ACCEPTANCE_LOCALES="en de"`
runs both languages, `SEMIO_DISK_FLOOR_GB` moves the stop floor. Steps: copy the journey file into `pg`; `components describe space`;
`🐍️build-os-hub.sh`; descriptor preflight; `dev hub --packages space,remodel --test-people`; `dev playground remodel-hub … --serve-existing`;
`browser-acceptance`. Its own servers and builds are stopped when it ends. The store laws (step 1 of the gap note) are not in it.
It has not been run beyond `--check` (21 GB free; descriptors refused as expected before the describe step).

### Why `space` is refused
Stale published generation, no code defect. The packed descriptor (`🛂️.descriptor.semio`, the only one the preflight reads) carries app
channel version 25 for `space` in `pg` (published 20 Dec) and for `space` and `remodel` in live; `pg` `remodel` carries 26 (published 23 Dec)
and passes. The constant is 26. `components describe space --profile release --facet browser` in `pg` fixes it; no patch. Side finding: the
`pg` `remodel` JSON mirror `🔣️.json` still says 25 and is newer than the pack, so something copied an old file over it.

### Disk floor and reuse
- Default floor in the script: 10 GB, below the 14 GB of the earlier head start. With 21 GB free, 14 GB leaves 7 GB for a 2 GB snapshot and
  4-8 GB of units. This is a decision to confirm; `SEMIO_DISK_FLOOR_GB=14` restores it.
- No `SEMIO_*` setting adds reuse. The managed compiler store sets `SEMIO_UNIT_CACHE_ROOT` (`…/state/b/r/m/u`) and the wrapper itself, for
  the warm describe lane and the fresh catalogue generation alike; the script only turns the remote cache off. `SEMIO_UNIT_CACHE=off` would
  disable it. What is kept is small: of 6.9 GB under `u`, 6.2 GB are lane target directories and under 1 GB is everything else. Count the
  catalogue build as mostly cold. The 15-25 GB estimate does not fit in 21 GB; expect the floor to stop step 5 unless room is made
  (`T/🗑️generated/b`, `/Volumes/SemioBuild/cut-state`, the latter needs a person).

### Serving
`--serve-existing` with `react` runs `activate` and then serves without building. It needs a published playground catalog in `pg` and staged
browser modules for `space` and `remodel` under `…/state/b/p/m/browser/release/modules`; today only `📸️remodel` is there. That `describe
--facet browser` stages the `space` module is not verified. If activation reports `space` missing or stale, build that component, then
resume with `SEMIO_ACCEPTANCE_FROM=hub`.

### Journey against the current shell
- Run panel: the framework panel has its own Start button for a tool with no run, so the journey no longer opens the Tool category first
  (`🧭️journey/🟦️.ts`, run-controls stage). Status, progress bar and chords are addressed as before.
- Export labels and the abort panel: the journey uses command verbs and `.status` keys, not label texts. No change needed.
- Finalize about 15 s with `Saving … %`: inside the 600 s wait; the final state `Finalized` is unchanged.
- One risk left: a download has 30 s (`operationTimeoutMs`), including the document export of the finalized result.
- `bun test` of the journey tests: 21 pass, 1 fails on `vi.runAllTimersAsync`, which Bun's runner lacks (not the edited stage). Vitest not run.

### A real result in the base journey
Nothing to add. The registered journey already finalizes the synthetic orbit in the editor, checks the peer's products, compares the
editor's and the viewer's document export byte for byte, and compares again after the cold reopen. What it needs from the Hub: the finalize
edit (about 4 MB) is over the 256 KiB referencing cut, so its payloads travel as blobs (`/spaces/{space}/blobs/{hash}`) and are restored at
check-in. `pg` has that browser transfer, the routes and the restore. It has never run against a real Hub, so a failure at finalize, peer
convergence or cold reopen points there first. Not covered: the viewer's rendered mesh counts (it is only checked to render something).
