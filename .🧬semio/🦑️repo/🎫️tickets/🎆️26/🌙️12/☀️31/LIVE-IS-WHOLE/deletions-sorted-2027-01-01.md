# The 127 code files that are gone on live but alive for the Macs, sorted (1 January 2027, 08:25)

Source: change-sets' gone-on-live-but-alive-in-the-journals-2027-01-01.tsv, without d/ (299) and tickets (189). Reading only; nothing was deleted or confirmed. Programs: sort-deletions.py, who-deleted.py.

**How own work was looked for:** size at each path on the eight running Macs (m01, m07, m10, m14, m15, m16, m18, m21) against the last sent text; every call was answered. A text changed without changing its size would not be seen. The other Macs were not asked.

## A. Meant to be gone: 112, no own work seen

| Files | What | By which landing | Where it is now | On the Macs |
|---|---|---|---|---|
| 8 | 🌎️hub norm, 📗️eurocode/🗃️apps/en1997 and en1998 | g1-m08's norm rebuild, 29 December | ⛰️eurocode-ground/🗃️apps, named in the hub's list | all eight |
| 90 | the rest of norm (hub composition and plugin) | the same rebuild | see below | all eight |
| 7 | glTF 🧩️omitted-glb | glb-chunks-have-their-own-emoji | 🗜️omitted-glb beside it, 6 of 7 with the same text | all eight |
| 5 | repo library 🗜️packed/🎓️reader | packed-way-leaves | removed on purpose: the store writes no packed objects any more | all eight |
| 1 | repo library ⏱️tar-drain test | install-equal-blobs | removed with its way | all eight |
| 1 | repo library 🎭️stage-overlays test | overlay-collector | removed with its way | all eight |

**The 90 of norm** are the 33 to 40 files "on nearly all Macs, missing on live only" and their neighbours. They are leftovers of crates that moved or were cut differently: hub 🗃️apps into 📒️energy and 📇️product-data, sheet-checks fields into ⚖️checks/📑️corrected-fields, seven old mutations of en1997 and en1998. For the single files a successor was not looked up one by one; the proof is that the rebuild names each for deletion.

**One loose end, independent of the deletions:** 📇️mutation-leaf-taxonomy-v1 and -v2 in norm's test fixtures still name those seven mutations with their old source files. Whether these lists are meant as a picture of an earlier state, g1-m08's author has to say.

## B. Should come back, or is no deletion: 1

ProgramBridge 🔐️native-query-reply-shapes.json (g1-m16, 07:57): is on live. Came while the list was made.

## C. In no landing: 14

| Files | What | Judgement |
|---|---|---|
| 1 | .claude/scheduled_tasks.lock | lock file of a running program, on all eight Macs. Should not be synced at all; leave it out of the release until somebody has said whose it is |
| 2 | optimize-on-a-mac.ts, set-aside-today-m22-m02.tsv | written into the root by the hub this night; on none of the eight |
| 1 | host-capacity 🧾️blockers/🧫️fixtures/minimum-wait.json | moved to ⏳️minimum-wait, same text; on none of the eight |
| 1 | host-capacity 🧾️blockers/minimum-wait.test.ts | ⏳️minimum-wait has a test of its own; on none of the eight |
| 9 | Puzzle snapshot-exchange-laws, dsl borrowed (4), surface paint script, plugin close-ladder and close-terminal, dsl schema-document-index | old, 30 November to 11 December; on none of the eight. Snapshot-exchange-laws, close-ladder and close-terminal live on beside their callers; the other six were not followed up |

For these 13 (all but the first) there is nothing to delete on the running Macs. 6 of the 127 have no deletion in git's history: the two root files, the two minimum-wait files, the surface script and the one in B.

## What follows

- 112 may go, by what can be seen here. 1 stays (B). 1 is to be left out (scheduled_tasks.lock). 13 make no difference.
- d/ and the tickets are not sorted yet.
- Letting deletions out is the coordinating session's and the user's decision.

## The pieces, for `repo replica intend`, at most 30 files each

After the 8 eurocode files. Includes the 35 norm files change-sets found later, so norm is 125. `--max` is only a ceiling: call group-may-go.py right before with `<folder>:<count>`, and go on only at MAY GO.

| Group | Files | Folder |
|---|---|---|
| norm, hub composition | 2 | `🌎️hub/🧩️compositions/📕️norm/📦️packages` |
| norm, hub composition | 1 | `🌎️hub/🧩️compositions/📕️norm/🖥️app-surface` |
| norm, hub composition | 8 | `🌎️hub/🧩️compositions/📕️norm/🗃️apps` |
| norm, hub composition | 1 | `🌎️hub/🧩️compositions/📕️norm/🦀️.rs` |
| norm, hub composition | 2 | `🌎️hub/🧩️compositions/📕️norm/🧩️component` |
| norm, hub composition | 3 | `🌎️hub/🧩️compositions/📕️norm/🧪️tests` |
| norm, plugin | 2 | `✏️s/🔌️plugins/📕️norm/⚖️compliance/🗣️reasons` |
| norm, plugin | 3 | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚖️en1990/🏅️standards/🔖️1/🪆️subsets/✳️any` |
| norm, plugin | 6 | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any` |
| norm, plugin | 30 | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations` |
| norm, plugin | 5 | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/⬆️change-uplift-var-destabilizing` |
| norm, plugin | 5 | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🏛️change-load-case-horiz-variable` |
| norm, plugin | 5 | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🏛️change-load-case-moment-variable` |
| norm, plugin | 6 | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🏛️change-load-case-vertical-var` |
| norm, plugin | 5 | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔄️change-pile-compression-variable` |
| norm, plugin | 5 | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔄️change-pile-tension-variable` |
| norm, plugin | 2 | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit` |
| norm, plugin | 3 | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧱️sheet-checks` |
| norm, plugin | 9 | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor` |
| norm, plugin | 1 | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧩️en1994/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📄️oracle-documents/slab-punching-pass` |
| norm, plugin | 1 | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/💧️part-3-moisture/📇️catalogue` |
| norm, plugin | 4 | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪨️en1996` |
| norm, plugin | 2 | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪵️en1995/🏅️standards/🔖️1/🪆️subsets/✳️any/🎬️scene/🖐️handcrafted` |
| norm, plugin | 2 | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪶️en1999/🏅️standards/🔖️1/🪆️subsets/✳️any/🎬️scene/🖐️handcrafted` |
| norm, plugin | 12 | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any` |
| repo library | 7 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library` |
| glTF | 7 | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/🧬️mutations/📃️document/🧩️omitted-glb` |

Sums: norm, hub composition 17, norm, plugin 108, repo library 7, glTF 7.
