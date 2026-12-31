# 🧮️ Which component is built where, and in which order (31 December 2026)

First version. Written by `build-order.py` and `build-split.py` from the closures in the manifests of live at 06:26.

| Way | Machine 1 | Machine 2 | Crates compiled in all |
|---|---|---|---|
| Everything on g1-m21 | 3,972 | – | 3,972 |
| Extension workspaces on machine 2 | 3,907 | 1,107 | 5,014 |
| **Best split found** (25 s of search) | 2,590 | 2,590 | 5,180 |
| For comparison: nothing kept from job to job | 54,091 | – | 54,091 |

**What follows**
- The extensions bring nothing on a machine of their own: machine 1 is spared 65 crates, machine 2 compiles 1,107. After the hub's components each of them needs 2 or 3 new crates.
- A second machine helps only when it takes large hub components too. Then the busier one has 35 % fewer crates.
- Start with everything on g1-m21 in the order of plan A. When g1-m18 joins, run the split again over what is still to do.

**What the figures do not say**
- Crates are not time: a large crate can take as long as a hundred small ones. Outside crates are not counted; every machine compiles those once more.
- Optional dependencies are counted, so the closures are upper figures.
- It is assumed that a unit made in one workspace serves the others. The second real run tests that. If it does not, the extension workspaces cost far more.
- 67 components are in it: the 72 of play counted at 06:26 without the 5 that have a current descriptor. The generator refuses 74 on live, so up to about a dozen are missing here (among them forms' new workspace, acoustic, demonstrator, nest, norm-eurocode-ground, norm-product-data, five of stdio). They are added when the hub need not be kept quiet, from the live of that time.
- **Check while it runs:** if the second real component compiles more than its own new crates, stop.

**Room on g1-m21** (figures of `remote-exec`)
- Its object store may hold 3 % (worker) or 6 % (builder) of 494 GB, about 15 or 30 GB; which role it has is not known yet. This morning it held 16.9 GB, 3.3 of them in the store that carried jobs use.
- A crate takes about 2.6 MB in a dev build on the hub; 4,000 would be about 10.5 GB. For wasm release it is not measured.
- What goes first when the store is full is being looked up. If shared crates went first, the whole order would lose its use.
- The hub's cache stays at its bound, so a second machine compiles the common crates itself.

**To note for each of the first two real runs:** seconds, highest memory, free disk before and after, crates really compiled.

# Plan A: everything on one machine

### machine 1: 67 components, 3972 crates to compile, 54091 if nothing were kept

| # | Component | New crates | Of its | Workspace |
|---|---|---|---|---|
| 1 | stdio-media | 568 | 568 | hub |
| 2 | cad-extension-aec-building-structure | 2 | 539 | own workspace |
| 3 | puzzle | 730 | 1281 | hub |
| 4 | cad-extension-spatial-shape | 2 | 539 | own workspace |
| 5 | flow-extension-bim | 2 | 637 | own workspace |
| 6 | flow-extension-dictionary | 2 | 637 | own workspace |
| 7 | flow-extension-list | 2 | 637 | own workspace |
| 8 | flow-extension-logic | 2 | 637 | own workspace |
| 9 | flow-extension-math | 2 | 637 | own workspace |
| 10 | flow-extension-primitive | 2 | 637 | own workspace |
| 11 | flow-extension-text | 3 | 638 | own workspace |
| 12 | imperative-extension-control | 3 | 544 | own workspace |
| 13 | imperative-extension-effect | 2 | 544 | own workspace |
| 14 | imperative-extension-logic | 2 | 544 | own workspace |
| 15 | imperative-extension-math | 2 | 544 | own workspace |
| 16 | imperative-extension-text | 2 | 544 | own workspace |
| 17 | sourcing-module-beams | 3 | 540 | own workspace |
| 18 | sourcing-module-slabs | 2 | 540 | own workspace |
| 19 | sourcing-module-windows | 2 | 540 | own workspace |
| 20 | flow-extension-draw | 4 | 639 | own workspace |
| 21 | stdio-binary | 9 | 594 | hub |
| 22 | stdio-pdf | 11 | 678 | hub |
| 23 | stdio-image | 14 | 654 | hub |
| 24 | flow | 30 | 865 | hub |
| 25 | lowpoly | 30 | 808 | hub |
| 26 | forms | 32 | 668 | hub |
| 27 | vcs | 28 | 676 | hub |
| 28 | stdio-office | 12 | 659 | hub |
| 29 | cad-extension-aec-building | 33 | 648 | own workspace |
| 30 | flow-extension-brep | 29 | 826 | own workspace |
| 31 | playbook-module-procedural | 2 | 828 | own workspace |
| 32 | process-extension-concrete | 14 | 682 | own workspace |
| 33 | process-extension-metal | 2 | 682 | own workspace |
| 34 | process-extension-robotic | 2 | 682 | own workspace |
| 35 | process-extension-wood | 2 | 682 | own workspace |
| 36 | stdio-cad | 24 | 742 | hub |
| 37 | draw | 46 | 899 | hub |
| 38 | note | 48 | 919 | hub |
| 39 | space | 27 | 745 | hub |
| 40 | stdio-mesh | 48 | 661 | hub |
| 41 | layout | 54 | 1053 | hub |
| 42 | gis | 56 | 1031 | hub |
| 43 | block | 63 | 1031 | hub |
| 44 | sequence | 65 | 931 | hub |
| 45 | imperative | 10 | 955 | hub |
| 46 | playbook | 9 | 1033 | hub |
| 47 | sourcing | 11 | 835 | own workspace |
| 48 | reasoning | 12 | 992 | hub |
| 49 | dag | 13 | 1000 | hub |
| 50 | mathematical | 13 | 989 | hub |
| 51 | writer | 14 | 1025 | hub |
| 52 | architect | 20 | 848 | hub |
| 53 | process | 30 | 978 | hub |
| 54 | cad | 40 | 985 | hub |
| 55 | animate | 42 | 1046 | hub |
| 56 | remodel | 68 | 1014 | hub |
| 57 | stdio-semio | 67 | 1252 | hub |
| 58 | stdio-bim | 61 | 699 | hub |
| 59 | fem | 79 | 1074 | hub |
| 60 | wfc | 82 | 1085 | hub |
| 61 | procedural | 111 | 1247 | hub |
| 62 | norm-energy | 129 | 879 | hub |
| 63 | energy | 142 | 957 | hub |
| 64 | norm-eurocode | 168 | 959 | hub |
| 65 | norm-eurocode-materials | 222 | 1015 | hub |
| 66 | bim | 256 | 1068 | hub |
| 67 | norm-eurocode-structural | 353 | 1146 | hub |

# Plan B: two machines

### machine 1: 48 components, 2590 crates to compile, 39055 if nothing were kept

| # | Component | New crates | Of its | Workspace |
|---|---|---|---|---|
| 1 | stdio-media | 568 | 568 | hub |
| 2 | cad-extension-aec-building-structure | 2 | 539 | own workspace |
| 3 | puzzle | 730 | 1281 | hub |
| 4 | flow-extension-bim | 2 | 637 | own workspace |
| 5 | flow-extension-dictionary | 2 | 637 | own workspace |
| 6 | flow-extension-list | 2 | 637 | own workspace |
| 7 | imperative-extension-math | 3 | 544 | own workspace |
| 8 | imperative-extension-text | 2 | 544 | own workspace |
| 9 | sourcing-module-beams | 3 | 540 | own workspace |
| 10 | sourcing-module-slabs | 2 | 540 | own workspace |
| 11 | sourcing-module-windows | 2 | 540 | own workspace |
| 12 | flow-extension-draw | 4 | 639 | own workspace |
| 13 | stdio-binary | 9 | 594 | hub |
| 14 | stdio-pdf | 11 | 678 | hub |
| 15 | stdio-image | 14 | 654 | hub |
| 16 | flow | 30 | 865 | hub |
| 17 | forms | 32 | 668 | hub |
| 18 | vcs | 28 | 676 | hub |
| 19 | stdio-office | 12 | 659 | hub |
| 20 | cad-extension-aec-building | 33 | 648 | own workspace |
| 21 | process-extension-concrete | 33 | 682 | own workspace |
| 22 | process-extension-metal | 2 | 682 | own workspace |
| 23 | process-extension-robotic | 2 | 682 | own workspace |
| 24 | process-extension-wood | 2 | 682 | own workspace |
| 25 | stdio-cad | 24 | 742 | hub |
| 26 | draw | 46 | 899 | hub |
| 27 | note | 48 | 919 | hub |
| 28 | space | 27 | 745 | hub |
| 29 | stdio-mesh | 48 | 661 | hub |
| 30 | layout | 55 | 1053 | hub |
| 31 | gis | 56 | 1031 | hub |
| 32 | block | 63 | 1031 | hub |
| 33 | sequence | 65 | 931 | hub |
| 34 | playbook | 10 | 1033 | hub |
| 35 | sourcing | 11 | 835 | own workspace |
| 36 | imperative | 12 | 955 | hub |
| 37 | reasoning | 12 | 992 | hub |
| 38 | dag | 13 | 1000 | hub |
| 39 | mathematical | 13 | 989 | hub |
| 40 | writer | 14 | 1025 | hub |
| 41 | architect | 20 | 848 | hub |
| 42 | process | 30 | 978 | hub |
| 43 | animate | 42 | 1046 | hub |
| 44 | cad | 42 | 985 | hub |
| 45 | stdio-semio | 74 | 1252 | hub |
| 46 | wfc | 82 | 1085 | hub |
| 47 | procedural | 111 | 1247 | hub |
| 48 | energy | 142 | 957 | hub |

### machine 2: 19 components, 2590 crates to compile, 15036 if nothing were kept

| # | Component | New crates | Of its | Workspace |
|---|---|---|---|---|
| 1 | norm-eurocode-structural | 1146 | 1146 | hub |
| 2 | cad-extension-spatial-shape | 2 | 539 | own workspace |
| 3 | imperative-extension-control | 7 | 544 | own workspace |
| 4 | imperative-extension-effect | 2 | 544 | own workspace |
| 5 | imperative-extension-logic | 2 | 544 | own workspace |
| 6 | flow-extension-logic | 87 | 637 | own workspace |
| 7 | flow-extension-math | 2 | 637 | own workspace |
| 8 | flow-extension-primitive | 2 | 637 | own workspace |
| 9 | flow-extension-text | 3 | 638 | own workspace |
| 10 | norm-energy | 88 | 879 | hub |
| 11 | stdio-bim | 106 | 699 | hub |
| 12 | flow-extension-brep | 148 | 826 | own workspace |
| 13 | playbook-module-procedural | 3 | 828 | own workspace |
| 14 | lowpoly | 86 | 808 | hub |
| 15 | fem | 156 | 1074 | hub |
| 16 | remodel | 105 | 1014 | hub |
| 17 | norm-eurocode | 166 | 959 | hub |
| 18 | norm-eurocode-materials | 222 | 1015 | hub |
| 19 | bim | 257 | 1068 | hub |

## 14:48 Decided with `remote-exec`

- Plan A: everything on g1-m21, in this order (3,972 crates of our own, against 54,091 if nothing is kept). g1-m18 takes no part for now; if it joins, split again over what is left. A second machine costs about 1,200 crates more in all, so only if time is the limit.
- Nothing starts before the small run on g1-m10 has answered the cache question and g1-m21 takes jobs again.
- 1st: stdio-media, 2nd: cad, both without the describing tool. If the 2nd compiles its common crates again: stop.
- Before the 3rd: estimate the whole plan (`carried-logs-compared.py <first log> <second log> --plan=3972`) and decide about a second machine.
- From the 3rd on each job also builds `semio-plugin-describe` once and describes its component. Gap in the plan: its crates are NOT in the 3,972. If the unit store works, they cost little from the second such job on; if not, they come again with every component. To be measured at the first job that describes.
- The figure covers 67 components; the about twelve missing ones are still to be added.

## 14:48 If the unit cache stays off in carried jobs: one job for many components

`cargo carried --packages=` takes up to 64 packages of one workspace, and inside one job each crate compiles once. `jobs-without-kept-crates.py`, own crates by name, 72 components with a known closure:

| Way | Crates compiled | Jobs |
|---|---|---|
| one job per component, nothing kept | 58,080 | 72 |
| one job per workspace, nothing kept | 20,922 | 28 |
| of that the hub's workspace (45 components) | 4,001 | 1 |
| everything kept (unit cache works) | 4,068 | 72 |

- The hub's components then need no unit cache. The official pass `component-pass-hub` builds its 46 components together as well, so the joint features are those of the release (read, not compared by output).
- The 27 extension workspaces (one component each) stay at 539 to 835 crates per job (16,921 in all). They can run side by side on several machines.
- Lower figures: two feature sets of one crate count once; third-party crates are not in it.
- Risk: one long job. Its limit is 14,400 s, and when it breaks everything is lost, because the next job gets a new lane. So first a small group (stdio-media with two more), then by the measured seconds as many as fit well below the limit.
- Not tried yet.

## 14:49 Cause found by `remote-exec`; nothing real starts before its cure is live

- No carried job uses the unit cache today, on any machine: the worker hands its job a plan that names 0 MB, so the native Cargo starts no compiler broker and leaves the cache out silently (run of 14:45 on g1-m10: `RUSTC_WRAPPER` empty, the other nine names missing).
- Cure: `a-lent-plan-names-its-booking-stage` (7fce5f32…), one line, tests first in the line. It replaces a first version that was red: the capacity gate would have refused every lent job.
- Order after its landing: (1) `remote-exec` runs my source 64d0bb33 twice on one machine, the second must restore both crates; (2) glTF's editor again, against 5 min 34 s; (3) stdio-media and cad on g1-m21; then plan A.
- The joint job for the hub's components stays the way out if the cure fails. Asked, not answered: whether the first group may be joint, and whether the describing step takes several components.

## 15:42 The cache works in carried jobs; memory is the next obstacle

- `remote-exec`, g1-m10, 15:38 and 15:39: the same small native job twice; five units from the fleet's cache, then all five from the machine's own. None compiled.
- A wasm library without a measured peak is planned with about 6,144 MB; the job had booked 2,048, and its request for the rest fails with a ledger error and waits without end. Both tries cancelled. No component starts until that is cured.
- Measured final steps (wasm32-wasip2): architect 8,131 MB (g1-m02, 28 Dec, development build), note 6,137 (hub, 21 Dec), flow brep 3,067 (hub, 26 Dec). No peak of a release build is known. The first two come from alarm lists, so they are the large ones, not typical ones.
- Therefore: stdio-media ALONE first, to get its peak, then groups. architect and note last: they may not fit a 16 GB machine at all. If so, play needs either a larger machine for them or a smaller final step.

## 15:43 Decided by the coordinating session: memory

- Every Mac of the fleet has 16 GB; the one larger machine besides the hub (g1-m05, Windows) stays closed; the hub stays out.
- First group is also the measurement. If g1-m21 does not grant 6,600 MB: tell `remote-exec` the most it grants and build stdio-media alone (the smallest of the three).
- architect and note: the last two of the round, each alone, peak of the final step noted. No change of code before that. Above about 4 GB, in this order: no debug information in the wasm release profile, more codegen units, thin or no LTO for the crate, then split the crate (with `lean-builds`).
- Read: neither `🌎️hub/Cargo.toml` nor `.cargo/config.toml` nor the root manifest sets a release profile. So Cargo's own values hold (no debug information, 16 codegen units, no fat LTO), unless a launcher adds flags. Then the first lever is already pulled and only more codegen units and splitting remain. Not measured.

## 15:47 Measured peaks of the final steps, from the repo's own limits list

Source: `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🏔️ceiling/🧬️schema/🔣️.json` (`carving`, `finalLinks`; wasm32-wasip2; the limit is 4,096 MB). The profile of each measurement is not named there. I had overlooked this list before.

| Component | MB | Reduction the list waits for |
|---|---|---|
| stdio | 9,306 | serial back end |
| process | 8,944 | thin LTO closure |
| architect | 8,131 (not in the list, g1-m02) | none begun |
| cad | 8,036 | thin LTO closure; the entry does not hold with LTO off |
| puzzle | 6,148 | thin LTO closure |
| flow | 5,105 | serial back end |
| space | 5,055 | serial back end |
| sourcing | 4,824 | split |
| note | 4,814 (guard: 6,137) | split |
| raster | 4,577 | serial back end |
| procedural | 4,553 | serial back end |
| stdio-office | 4,231 | serial back end |
| sourcing beams, slabs, windows | 4,221, 4,196, 4,116 | split |

- So 15 components are known above 4 GB, not two.
- **First group changed:** stdio-media, stdio-binary, stdio-image (685 own crates together, 1,816 one by one). stdio goes to the end with the others of this table.
- **LTO for the first round: off, only in the carried source, never on live.** No workspace sets a release profile, so nothing asks for LTO. The descriptors carry no build profile, digest or size. Broker (`remote-exec`): 3,072 MB are planned then instead of 6,144.
- Whether the RELEASE of play is built without LTO is decided after one component was built both ways: size, start time, peak.
- To be said to the workspace manifest (`[profile.release] lto = "off"`), not to `.cargo/config.toml`: the job runs in the worker's checkout, whose own config Cargo reads.

## 15:47 Agreed by the coordinating session

1. First group: stdio-media, stdio-binary, stdio-image, LTO off, 3,072 MB.
2. Then the other light ones in groups; the 15 heavy ones each alone, from light to heavy. Every measured peak goes into the repo's limits list WITH its profile (as a stage).
3. Release with or without LTO: stdio-media both ways, compared by compressed size, peak, and time to start in the browser. Below about 10 % difference in compressed size: LTO off for good.
4. What stays above 4 GB with LTO off: `lean-builds` looks for the cause later, not for this release. (The heavy ones still have to be built once for this release; where, if they do not fit, is open.)

## 16:29 The large run waits for the SDK file

- The source for the first jobs holds three unlanded stages of `live-is-whole` (12 files), written by `overlay-in-source.py`; list and sums in `play-whole-folder.overlay.json`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs` may land in another form: lines of g1-m11 (decision of the coordinating session by 18:00), and `scene_surface_within_credits` may drop out. Any other text makes every component compile again.
- So now only stdio-media, stdio-binary, stdio-image: do they compile for wasm32-wasip2, their peaks, size and time. The groups for all others start after that decision, from a source laid or refreshed then. Their descriptors are taken from that round, not from this one, if the file changed.

## 16:59 The release profile is decided by the repo already: size, without LTO

- `🎚️mode/🦀️profile/🧬️schema/🔣️.json`: `componentLinks.release` = lean, no exception; settings `component-lean`: opt-level s, 16 codegen units, no debug information, LTO off. So the question "release with or without LTO" is answered by policy; no comparison of both is needed.
- My source had only LTO off (Cargo's level 3 otherwise): other code, other cache keys. Line 1 (stdio-media, from 16:44:46) runs with that and proves only that the SDK and the crate compile.
- `release-profile-in-source.ts` writes the block of `renderCargoProfileConfigurationV1` into the 29 workspace manifests of a laid source (13,027 characters each, with the compute crates at level 3). It replaces what `lto-off-in-source.py` wrote.
- Measured on the hub, 26 and 27 December, with `release+lto-off+cgu-16`, wasm32-wasip2, final step: flow brep 3,067 MB (55 s), flow bim 1,674, dictionary 1,668, primitive 1,663, list 1,663. So the 4 GB list above, whose profiles are not named, may be far too high for the release.
- After the SDK landed at 16:53:41 the plugin file in the source equals live.

## 17:12 First try of stdio-media (line 1, wrong profile): stopped by the watcher

g1-m21, 16:44:46 to 17:09:13, 1,508 s: 536 crates, 727 units compiled, 8 restored, 734 stored; lane p3c86f; disk 117.4 to 112.5 GiB; lowest free memory 3,652 MB; no error line. Stopped because a request of the machine's own had waited 123 s for memory, just after the landing of 17:05 to 17:08 restarted services there. It was at `semio-plugin-actor-input-wire`, so neither the whole SDK nor stdio-media is proven for wasm32-wasip2. Not repeated; line 2 builds the same with the right profile.

## 17:27 Groups of two, because the machine's own work may stop a job

`remote-exec`: g1-m21 has regular work of its own (at 17:27 a Cargo build and one waiting for up to 7,680 MB), so a long job can be stopped again after two minutes of waiting. A stopped job returns nothing, but its finished units stay in the cache. So groups of two (`light-groups.txt`, `play-light-queue.jsonl`). The booking stays 3,200 MB until three components are measured there: before that a final step is predicted at 3,072 and would wait without end in a smaller booking. After that 2,048 for those measured below about 1,700.

## 17:51 Units of the measured peaks

My figures of 16:59 count 1,000,000 bytes. In the unit of the bookings (1,048,576): flow brep 2,925 MB, flow bim, dictionary, primitive and list about 1,590. They are the largest single process, not the sum of compiler and linker.
