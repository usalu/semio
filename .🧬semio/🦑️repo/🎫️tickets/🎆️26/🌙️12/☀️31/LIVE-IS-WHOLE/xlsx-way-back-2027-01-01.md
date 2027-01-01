# XLSX: the way back, if the author on g1-m11 cannot be reached or says "not finished" (1 January 2027, 07:20)

**Prepared, NOT landed, and not compiled yet.** It counts only when the author says (b), or the coordinating session decides at midday. The questions stand in g1-server-4246. Somebody was at work on XLSX on g1-m11 at 06:42 today, so their own word is the better way.

## In short

- **The last time XLSX was whole on live is 27 December, 04:35** (commit 50d29c53c11, 1,531 files). By 16:00 that day it already named 31 files nobody had sent. So the two callers alone, or a return to the afternoon, would not do; that was my first idea and it is wrong.
- **What goes back:** 153 files get the text of that moment. All 153 texts are at hand.
- **What came since:** 306 new files. Nobody names them any more then; they could stay as they are or go later. The stage leaves them where they are.
- **By name it closes:** 723 sources read, none names a missing file. Cargo accepts the hub with a new lock: three crates go (destination-work, worksheet-cells, worksheet-primitives), none comes, seven change their dependencies. Nothing outside.
- **Whether it compiles is open.** That it named nothing missing on 27 December does not say that it compiled then.

## What it costs

| Author | Files that go back or are no longer used |
|---|---|
| g1-m11 | 106 changed, 34 new, 1 deleted; their own newer texts on their Mac are not touched as long as its sync is off |
| the hub, for g1-m11 | 222 new files, 203 of them brought on 27 December from 17:53 to 20:32 as relief for what live named, 9 changed |
| g1-m10 | 41, nearly all sent within two minutes, 27 December, 13:02 and 13:03 |
| g1-m22 | 34, 28 December: among them one step through the mutations (14:13) and the insertion of worksheets (12:57) |
| g1-m15 | 5 |
| g1-m16 | 4 |
| g1-m01, g1-m07, g1-m21 | 1 each |

Each of these seven has to be told before. The single files stand below.

**On g1-m11 itself:** its sync is off, so nothing arrives there. But when it is switched on, 140 files of its own sent work would be taken back there too, and where it has a newer own text, that one would be replaced whole. So the way back puts all of XLSX on g1-m11 onto the protection list. The same holds for g1-m08 (37 files with own texts of both).

## Three ways, by what they cost

| | What | Loses | Brings |
|---|---|---|---|
| A | the author finishes, and it lands as one piece | nothing | everything, when they are ready |
| B | the way back as laid here | four days of XLSX on live for seven authors, until A | 14 components may build, if it compiles |
| C | forward on live: g1-m08's two files, one manifest line, and the callers of the link module and of the continuation go back one by one | less than B | tried in the night: each closed gap showed the next one; where it ends is not known |

**My recommendation: A, by a word today. B only if nobody can be reached by midday and the compile is green.**

## What is ready

- `xlsx-way-back-CHECK-ONLY-stage`, 153 files with their sums of now as bases. It is not to land as it is: the hub's lock belongs to it, and entries for seven authors.
- The compile, to be run when nobody waits on the Macs: semio-s-artifact-stdio-xlsx-base, and the two smallest of the 14 components with XLSX: semio-hub-stdio-office-xlsx-prototype-component (814 packages) and semio-hub-vcs-component (857). Folder whole-64, laid as soon as the hub is calm.
- Programs: xlsx-whole-when.py (when was it whole), xlsx-state-at.py (any minute, and who sent what since), xlsx-lay-way-back.py.

Of the 14: xlsx-prototype, office, vcs, architect, fem and sequence need neither norm nor the B-Rep session. So these six are what B can open by itself. The other eight wait for norm or the B-Rep mend as well.

**Not used:** no text of g1-m11 that was never sent. The night's trials are in xlsx-way-back-night-notes-2027-01-01.md.

## The other authors' files

**g1-m01: 1 files**

| Last sent | What | File |
|---|---|---|
| 31 Dec 09:04 | changed | 🧪️tests/📚️whole-pack-reopen/🦀️.rs |

**g1-m07: 1 files**

| Last sent | What | File |
|---|---|---|
| 27 Dec 04:47 | changed | …/🧱️base/🧬️schema/🧮️calculation/🎛️functions/🧪️tests/completion-cases.json |

**g1-m10: 41 files**

| Last sent | What | File |
|---|---|---|
| 27 Dec 13:02 | new file | …/🧱️base/✏️editor/📋️clipboard/tab-separated.rs |
| 27 Dec 13:02 | new file | …/🧱️base/✏️editor/📚️worksheet-name/blank-document.rs |
| 27 Dec 13:02 | new file | …/🧱️base/✏️editor/📚️worksheet-name/blank-payload.rs |
| 27 Dec 13:02 | new file | …/🧱️base/✏️editor/📚️worksheet-name/collector.rs |
| 27 Dec 13:02 | new file | …/🧱️base/✏️editor/📚️worksheet-name/part-fields.rs |
| 27 Dec 13:02 | new file | …/🧱️base/✏️editor/📚️worksheet-name/sheet-entry.rs |
| 27 Dec 13:02 | new file | …/🧱️base/✏️editor/📚️worksheet-name/slot.rs |
| 27 Dec 13:02 | new file | …/🧱️base/✏️editor/📚️worksheet-name/🦀️.rs |
| 27 Dec 13:02 | new file | …/🧱️base/✏️editor/🔎️find/discovery.rs |
| 27 Dec 13:02 | new file | …/🧱️base/✏️editor/🔎️find/matcher.rs |
| 27 Dec 13:02 | new file | …/🧱️base/✏️editor/🔎️find/scan.rs |
| 27 Dec 13:02 | new file | …/🧱️base/✏️editor/🔎️find/🧪️tests/🔬️unit/goto.json |
| 27 Dec 13:02 | new file | …/🧱️base/✏️editor/🔎️find/🧪️tests/🧫️fixtures/engagement.json |
| 27 Dec 13:02 | new file | …/🧱️base/✏️editor/🔎️find/🧪️tests/🧫️fixtures/matches.json |
| 27 Dec 13:02 | new file | …/🧱️base/✏️editor/🔎️find/🧪️tests/🧫️fixtures/merged-navigation.json |
| 27 Dec 13:02 | new file | …/🧱️base/✏️editor/🔎️find/🧪️tests/🧫️fixtures/sheet-find.json |
| 27 Dec 13:02 | new file | …/🧱️base/👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/cartesian-geometry.rs |
| 27 Dec 13:02 | new file | …/🧱️base/👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/pie-geometry.rs |
| 29 Dec 00:43 | changed | …/🧱️base/📌️worksheet-pin/🎚️config.rs |
| 27 Dec 13:02 | new file | …/🧱️base/🧬️schema/💡️inferences/📘️workbook/bands-fixture.tsv |
| 27 Dec 13:03 | new file | …/🧱️base/🧬️schema/💡️inferences/📘️workbook/bands.rs |
| 27 Dec 13:03 | new file | …/🧱️base/🧬️schema/💡️inferences/📘️workbook/worksheet-names.rs |
| 27 Dec 13:03 | new file | …/🧱️base/🧬️schema/💡️inferences/🧭️cell-address/worksheet-sheet-id.rs |
| 27 Dec 13:03 | new file | …/🧱️base/🧬️schema/💡️inferences/🧭️cell-address/🎨️cell-style/🦀️.rs |
| 27 Dec 13:03 | new file | …/🧱️base/🧬️schema/💡️inferences/🧭️cell-address/🪟️sheet-pane/frozen-grid-fixture.tsv |
| 27 Dec 13:03 | new file | …/🧱️base/🧬️schema/💡️inferences/🧭️cell-address/🪟️sheet-pane/frozen-grid-test.rs |
| 27 Dec 13:03 | new file | …/🧱️base/🧬️schema/💡️inferences/🧭️cell-address/🪟️sheet-pane/frozen-grid.rs |
| 27 Dec 13:03 | new file | …/🧱️base/🧬️schema/💡️inferences/🧭️cell-address/🪟️sheet-pane/🦀️.rs |
| 27 Dec 13:03 | new file | …/🧱️base/🧬️schema/📘️workbook-selection/append-metadata.rs |
| 27 Dec 13:03 | new file | …/🧱️base/🧬️schema/📘️workbook-selection/override-path.rs |
| 27 Dec 13:03 | new file | …/🧱️base/🧬️schema/📘️workbook-selection/🧪️tests/append-metadata.json |
| 27 Dec 13:03 | new file | …/🧱️base/🧬️schema/📘️workbook-selection/🧪️tests/override-path.json |
| 27 Dec 13:03 | new file | …/🧱️base/🧬️schema/📸️snapshot/part-kind.rs |
| 27 Dec 13:03 | new file | …/🧱️base/🧬️schema/🔺️diff/worksheet-insert-link.rs |
| 27 Dec 13:03 | new file | …/🧱️base/🧬️schema/🗣️vocabulary/sheet-id.rs |
| 27 Dec 13:03 | new file | …/🧱️base/🧬️schema/🗣️vocabulary/worksheet-part-ordinal.rs |
| 27 Dec 13:03 | new file | …/🧱️base/🧬️schema/🗣️vocabulary/worksheet-part-selection.rs |
| 27 Dec 13:03 | new file | …/🧱️base/🧬️schema/🗣️vocabulary/worksheet-relationship-slot.rs |
| 27 Dec 13:03 | new file | …/🧱️base/🧬️schema/🗣️vocabulary/🧮️formula/🌐️notation/🔣️names.tsv |
| 27 Dec 13:03 | new file | …/🧱️base/🧬️schema/🗣️vocabulary/🧮️formula/🌐️notation/🦀️.rs |
| 27 Dec 13:03 | new file | …/🧱️base/🧬️schema/🧬️mutations/🧭️canonical-edit/sheet-slot-identity.rs |

**g1-m15: 5 files**

| Last sent | What | File |
|---|---|---|
| 27 Dec 17:40 | new file | …/🧱️base/✏️editor/🔎️find/job.rs |
| 30 Dec 03:55 | new file | …/🧱️base/✏️editor/🔎️find/🧪️tests/🧫️fixtures/engagement.test.ts |
| 30 Dec 03:55 | new file | …/🧱️base/🧬️schema/💡️inferences/🧭️cell-address/🪟️sheet-pane/frozen-grid-oracle.test.ts |
| 30 Dec 01:27 | changed | …/🧱️base/🧬️schema/🗣️vocabulary/🦀️.rs |
| 30 Dec 01:27 | changed | …/🧱️base/🧬️schema/🗣️vocabulary/🧪️tests/🔬️namespaces/🦀️.rs |

**g1-m16: 4 files**

| Last sent | What | File |
|---|---|---|
| 31 Dec 19:49 | changed | …/🌉️transitional/✏️editor/🧪️tests/🔬️media-in/🦀️.rs |
| 31 Dec 19:36 | changed | …/🧱️base/✏️editor/🧪️tests/🔬️shell-commands/🦀️.rs |
| 27 Dec 11:25 | new file | …/🧱️base/🧬️schema/💡️inferences/🧩️worksheet-primitives/📦️packages/🦀️rust/Cargo.toml |
| 27 Dec 11:25 | new file | …/🧱️base/🧬️schema/💡️inferences/🧩️worksheet-primitives/📦️packages/🦀️rust/🦀️.rs |

**g1-m21: 1 files**

| Last sent | What | File |
|---|---|---|
| 30 Dec 06:31 | changed | …/🧱️base/🧬️schema/💡️inferences/🪟️viewport-index/🧪️tests/physical.schema.json |

**g1-m22: 34 files**

| Last sent | What | File |
|---|---|---|
| 28 Dec 08:42 | changed | …/🧱️base/✏️editor/📋️clipboard/🧪️tests/🔬️unit/🦀️.rs |
| 28 Dec 14:13 | changed | …/🧱️base/🔮️oracles/🔣️.json |
| 28 Dec 07:00 | changed | …/🧱️base/🚪️io/💾️binary/🔺️diff/🦀️.rs |
| 28 Dec 07:00 | changed | …/🧱️base/🚪️io/📝️text/🔺️diff/🦀️.rs |
| 28 Dec 14:13 | changed | …/🧱️base/🚪️io/📝️text/🧬️mutations/📖️.grammar.semio |
| 28 Dec 14:13 | changed | …/🧱️base/🚪️io/📝️text/🧬️mutations/🦀️.rs |
| 27 Dec 11:10 | changed | …/🧱️base/🧬️schema/💡️inferences/📦️packages/🦀️rust/🦀️.rs |
| 28 Dec 07:00 | changed | …/🧱️base/🧬️schema/💡️inferences/🔢️number-format/draft.rs |
| 28 Dec 02:34 | changed | …/🧱️base/🧬️schema/💡️inferences/🧪️tests/🔬️worksheet-cursors/🦀️.rs |
| 28 Dec 02:34 | changed | …/🧱️base/🧬️schema/💡️inferences/🧭️cell-address/🔎️worksheet-cells/🦀️.rs |
| 28 Dec 02:34 | new file | …/🧱️base/🧬️schema/💡️inferences/🧭️cell-address/🔤️cell-text/🦀️.rs |
| 28 Dec 20:51 | changed | …/🧱️base/🧬️schema/💡️inferences/🧭️cell-address/🔤️shared-string-table/🦀️.rs |
| 28 Dec 02:34 | changed | …/🧱️base/🧬️schema/💡️inferences/🧭️cell-address/🦀️.rs |
| 28 Dec 20:51 | changed | …/🧱️base/🧬️schema/💡️inferences/🧭️cell-address/🧭️worksheet-identity/🦀️.rs |
| 28 Dec 07:00 | changed | …/🧱️base/🧬️schema/💡️inferences/🧮️cell-nodes/🦀️.rs |
| 28 Dec 20:51 | changed | …/🧱️base/🧬️schema/📘️workbook-selection/📦️packages/🦀️rust/🦀️.rs |
| 28 Dec 20:51 | new file | …/🧱️base/🧬️schema/📘️workbook-selection/🧪️tests/🔬️discovery/🦀️.rs |
| 28 Dec 07:00 | changed | …/🧱️base/🧬️schema/📸️snapshot/🟦️.ts |
| 28 Dec 12:57 | new file | …/🧱️base/🧬️schema/🔺️diff/worksheet-insert-inventory.json |
| 28 Dec 12:57 | new file | …/🧱️base/🧬️schema/🔺️diff/worksheet-insert-inventory.rs |
| 28 Dec 22:15 | changed | …/🧱️base/🧬️schema/🔺️diff/🪡️worksheet-cells/🦀️.rs |
| 28 Dec 07:00 | changed | …/🧱️base/🧬️schema/🧪️tests/🔬️unit/🦀️.rs |
| 28 Dec 07:00 | changed | …/🧱️base/🧬️schema/🧬️mutations/✍️set-cell/🧬️schema/🔣️.json |
| 28 Dec 07:00 | changed | …/🧱️base/🧬️schema/🧬️mutations/➕️insert-cell/🧬️schema/🔣️.json |
| 28 Dec 07:00 | changed | …/🧱️base/🧬️schema/🧬️mutations/🔁️replace-cells/🧬️schema/🔣️.json |
| 28 Dec 14:13 | changed | …/🧱️base/🧬️schema/🧬️mutations/🔗️.graphql |
| 28 Dec 14:13 | changed | …/🧱️base/🧬️schema/🧬️mutations/🔣️.json |
| 28 Dec 14:13 | changed | …/🧱️base/🧬️schema/🧬️mutations/🛰️.proto |
| 28 Dec 14:13 | changed | …/🧱️base/🧬️schema/🧬️mutations/🟦️.ts |
| 28 Dec 14:13 | changed | …/🧱️base/🧬️schema/🧬️mutations/🦀️.rs |
| 28 Dec 12:57 | new file | …/🧱️base/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/worksheet-insert-proof.rs |
| 28 Dec 14:13 | changed | …/🧱️base/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs |
| 28 Dec 07:00 | changed | …/🧱️base/🧬️schema/🧬️mutations/🧮️update-array-formula/🧬️schema/🔣️.json |
| 28 Dec 02:34 | changed | …/🧱️base/🧬️schema/🧮️calculation/🔤️text/join.rs |
