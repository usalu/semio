# Release build plan (channel 27), STACK agent, 24 Dec

The channel 26 stack is **not** compiled (decision of 17:23); its staged copy `/Users/ueli/.l/3f08/c/451bedfe9a5d` stays as the reference for what each patch means. The older text is kept at the end.

## Trees

| tree | what |
|---|---|
| `/Users/ueli/.l/3f08/next27` | carried source copy of the remote check worker, read only. It is the live-next line, not plain live (has `spr/history/🪟️window`, which live lacks). Which round cannot be pinned: no hash list of a round is replicated here; newest files 16:44, after round 10's copy, so design B (history window) counts as unproven |
| base27 (`second-build/base27.txt`) | next27 + 117 files the carried source left out + the two source fixes of the first build + refreshed locks, sealed against `194f6609cf16`; unpatched |
| release27 (`second-build/release27.txt`) | writable tree the two porters patch (`port-a.md`, `port-b.md`); base additions are in since 18:0x (111 files, both fixes), locks not yet refreshed |

Plain live was not used: hub lock refused, 8 manifest faults, 1 declared module without a file (flow semio/flow export serializer).

## After both port logs report done (once)

```sh
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END"
NEXT=~/.l/3f08/release27 RECORD=release27-sealed.txt python3 -I "$T/second-build/base27.py"   # locks (all workspaces), seal
R=$(cat "$T/second-build/release27-sealed.txt")
python3 -I "$T/manifest-completeness.py" "$R"; python3 -I "$T/source-completeness.py" "$R" 24
python3 -I "$T/source-limits.py" "$R"      # crate limits, before anything compiles
python3 -I "$T/check-notices.py" "$R"
```

The two "NOT applied" lines for the source fixes are expected there (they are in the tree already).

## Release compile check (BUILD agent, after draw, math and the flow browser engine of 194f6609cf16)

```sh
bash "$T/second-build/check.sh"
```

Procedural hub component first, then the draw extension; `check --keep-going --locked --lib --target wasm32-wasip2`, prototype, on the sealed tree (`second-build/release27-sealed.txt`). It rebases the warm lanes to that root, holds the tree and ends the fleet retries. Never run.

`second-build/seal-and-retry.sh` (running) produces the sealed tree within four hours: it refreshes the locks in the "SLOT site build" pause, waits for `second-build/read-check-a.done` and `read-check-b.done`, re-measures the crate limits (stops if one is over), refreshes the locks again if a `Cargo.toml` changed, seals, holds, writes the sealed path to `coordination-1222.md`, and offers the check to the fleet with `--on any` every 30 minutes until the local check starts. Output: `🗑️generated/second-build/seal-and-retry.out`.

 (BUILD agent, only after the first build has ended)

```sh
bash "$T/second-build/release.sh"
```

Lanes belong to one capture path, so the warm units of the first build cannot serve this capture; only when the image has less than 6400 MiB free it parks the earlier lanes (`park-units.py`, to `~/Library/Caches/semio/parked-units/before-release-*`, back with `park-units.py back`), builds `procedural` to open the new warm lane, then draw, brep, math, list, primitive, text, logic, dictionary, bim, flow, playbook, playbook-module-procedural through `describe-all-groups.sh`, which parks finished units when less than 4900 MiB are free in the 12 GB image. It needs 28 GB free on the disk. Undo of the parking: `python3 "$T/park-units.py" back <lane> <name>`. Then the engine and browser packages, and the site with `SEMIO_OWNED_SOURCE_SNAPSHOT=$R`. `release.sh` has never run. `node_modules` is the install of the first capture; `bun.lock` of next27 is identical to it.

## Patches

`second-build/rebase-a.md` (43) and `rebase-b.md` (51). Release 1 cut (coordinator 17:53): P1 of both lists, 2D 99, 18, b4, b5, b6, b7, e5; 3D 300-310, 414, 415, 420-422, 425, 426; no P4, P3 only where needed. Held: `speed-next/01` (can slow a calculation that is silent for over 15 s up to tenfold; waits for an idle-CPU measurement). Not ported: 3d 205, 424 (f1 replaces it), 430-444, 450, flow 11-19, b5g, 432-436.

---

# Obsolete: second build on channel 26

## Where it stands

- **Base copy:** `/Users/ueli/.l/3f08/c/90a4284d8418` = first-build copy `194f6609cf16` + stack B, app channel 26, read only.
- **Staged copy:** @ROOT@
- The live tree is at channel 27. This candidate stays on channel 26, so host code, workers and components all come from the staged copy.

## Start command (BUILD agent, when no first-build job runs)

```sh
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END"
bash "$T/second-build/start.sh" procedural flow-extension-draw flow-extension-brep flow-extension-math
```

Then the site command with `SEMIO_OWNED_SOURCE_SNAPSHOT=$(cat "$T/second-build/root.txt")`. Components not named above (flow, playbook, other extensions) are added as arguments as needed. The descriptor of `flow-extension-draw` must be built again (e2 adds controls).

If the first build needed source fixes in a new capture `X`, restage first: `bash "$T/second-build/stage.sh" X [<extra patch>...]` (takes what `X` changed against `194f6609cf16`).

`start.sh` has never been run.

## Contents (`second-build/patches.txt`, 54 patches in apply order)

"Live" = dry run of the patch in stack order against the live tree; a rejection can follow from an earlier one.

| patch | feature | state | in | reason |
|---|---|---|---|---|
| B, 36 patches | file import and export, stepped kernel jobs, binary lane, graph authoring and clipboard | in the base copy; not in live (9 apply, 27 reject) | yes (base) | has waited longest; the rest is written on it |
| C: flow 05-08 | list input rule, clock stride, reply size, second caller waits | applies on base | yes | a refused evaluate no longer blocks later ones |
| C: 2d c-1 to c-6, b2 | refresh scope, scene pages, path reuse, fewer clones | applies on base | yes | speed; E is written on it |
| C: 3d 401-412 | early preview, resume, binary mesh, refresh and settle speed | applies on base | yes | 2D and 3D speed |
| C: 2d c-7 to c-15 | retained wires, tables, sliders, presence | applies on base | yes | parity; c-15 index rows present |
| C: flow 09, 10 | cycle fails only its nodes; bypass and disable model | applies on base | yes | 09 is a localized error; 10 has no UI |
| D: d2-3d-replay-rules | replay rules | applies on base | yes | part of the C/D base of E |
| 3d 200-204 | fillet notice, blend clamp, point loops, tessellation notices, coincident supports | applies | yes | fewer refusals and silent changes |
| 3d 421 | STEP in import/export dialogs (law) | applies | yes | small |
| 3d 420 | per-node preview toggle | applies | yes | user gap 1 (3D) |
| 3d 422 | node outputs in the inspector | applies | yes | data panel |
| 3d 423 | retained wire guard | applies | yes | parity |
| 3d 425, 426 | 3MF codec, export and import | applies | yes | 3MF |
| 2d e1 | paint only output-wired drawings, unstyled shapes visible, auto-framing | applies | yes | 2D gaps 1, 2, 6; the new examples need it |
| 2d e3 | export and run: evaluation progress and cancel, import wiring, slider name | applies | yes | 2D gaps 8, 9, 17 |
| flow 20 | playbook export and localized texts | applies | yes | localized messages |
| 2d e2 (`second-build/e2-operator-inputs.rebased.patch`) | text, toggle, colour, point inputs on nodes | rebased | yes | 2D gap 3 |
| `second-build/fix-2d-editor-commands-dependencies` | two missing crate dependencies of e3 | new | yes | compile fault found by reading |
| 2d examples.patch | six 2D examples | applies | yes | requested |
| `second-build/fix-2d-viewer-examples` | viewer offers the examples, one law | new | yes | viewer offered none |
| speed-next/02 | one blocked-port projection per status census | applies | yes | quadratic to linear; low risk |
| speed-next/01 | quiet drain pace | applies to base | **held** | can slow a calculation that is silent for over 15 s up to tenfold; waits for an idle-CPU measurement in the first browser run |
| speed-next/03 | packed manifest offline | live only | no | the base has no packed loader |
| 3d 424 | frame all / selection buttons | rejects on base and live | no | written on another machine's keyboard-camera and view-fit change that the base lacks; React already has Shift+1/2 and 3D auto-fits |
| 3d 450 | bypass/disable UI | rejects on base (6 files) | no | not in the priority list; rebasing node painting is risk |
| 3d 205 | chunked decoders | held | no | two crates over 4000 lines; needs a crate split |
| 3d 430, 431 | hub byte admission and files | 430 applies, 431 rejects | no | content references unfinished |
| 3d 432, 433, 435, 436 | byte transfer | `.held` | no | held by their author |
| 3d 440-444 | content delivery | 440 and 442 reject on base | no | unfinished feature |
| flow 11-19 | imported files in evaluation | several reject on base | no | editors never call the feed gate, node states not shown, 2D/3D codecs open |
| 2d e4, e5 | selection sync and picking, inspector inputs | not written | no | no patch exists: 2D gaps 5 and 7 stay open |
| 2d b5g | gis vector faults | `.held` | no | waits for another machine's gis change; no component of ours uses gis |

Still open of the top gaps: selection sync and picking (2D), 2D property inspector, fit buttons, most of the message localization (2D gap 10).

## Conflicts resolved

- **e2** was written on live files that have since gained `corners_of` and `ColdRetire` test helpers from other work. On the base only the context differed; the patch was applied with fuzz 3, the result read, and written out as an exact (`-F0`) patch. The live additions are not taken into the base.
- **speed-next/02, examples.patch:** apply exactly on top of the stack.
- **Not done:** B, C, D, E are not rebased onto the live tree (channel 27). Landing needs it; live rejects in B: 187-189b, 18, b4, b5, b6, 190b-197, 300, 301, 305, b7, 307-310, 414, 415.

## Checks

Run:
- Patch dry runs on copies (live and base), and the apply itself in `stage.sh`.
- Schema document index: every schema document with a new `$id` in the changed files is named by a shard (7 new, 0 missing).
@CHECKS@

Only read (no compiler, no test, no browser ran on any of this):
- e1, e2, e3, flow 20: one reader; one fault (fixed above). Its TypeScript and JSON parts were not checked.
- 420, 422, 423, 425, 426: one reader; no fault.
- 200-204: checked by an earlier session. B and C: cross review of 23 Dec; the 4xx speed patches of C were only partly read.
- examples.patch (set-active-example, its test, the editor's catalogue), the viewer fix, speed-next/02: read here; no fault. Every `neuron-kind` of the six assets occurs as a text in the non-test sources of the flow extensions; variadic ports are written `@"0"`. **The assets were not parsed** (no DSL parser run); port names were not checked against operator inputs.

## Open risks

- No Rust of stacks B to E has ever compiled. Expect compile faults in several rounds; C alone is 34 patches.
- The first build's warm lane does not carry over to a new capture path: plan for a cold component pass (compiler image space, unit store needs over 28 GB free disk).
- New dependency edges (e1, e3, 423, 425, c-15): locks were resolved in the staged copy, not confirmed by a build.
- Derived macros (records, mutation leaves, retirement) can only be judged by the compiler.
- 425/426: no stdio artifact for `stdio.3mf`; whether anything refuses that at run time is unknown.
- The viewer fix makes the examples loadable by id in the viewer; whether its navbar lists them was not verified (the viewer registration passes an empty example list).
