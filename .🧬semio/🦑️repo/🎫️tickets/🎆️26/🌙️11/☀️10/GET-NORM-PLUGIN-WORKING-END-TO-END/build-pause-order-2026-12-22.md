# Next build pause: order, time, precondition

**Order of 23 December: `bun build-pause.ts` (rehearsal by default, `--go` applies).** Its step list is the order that counts; where the sections below differ, the script and `build-pause-rehearsal-2026-12-23.md` are right. New patches go into the ticket under the slot name of the script, or get a step there.

State 22 December, evening. Nothing below is applied. All patches are files of this ticket folder, each with a reverse patch or usable with `git apply -R`.

"Apply" times are what tonight's batches took: seconds to apply, a few minutes for checks when memory is granted at once (grant waits of 15 to 40 minutes happened tonight and come on top).

| # | Item | Patches | Time | Precondition |
|---|---|---|---|---|
| 1 | Stage 1b | `tooling-slot-stage1b.patch` (18 files) | apply and TypeScript checks about 10 min; never run as a test set | **A pause is not enough.** It touches the three held conflicts, publication and the replica: needs the user's decision to lift that hold. Without it, skip to item 2 (stage 2 does not depend on 1b) |
| 2 | Stage 2 | `tooling-slot-stage2-native.patch` (30 files, contains `cli-root-diagnostic` and `reinstall-log-identity`), then `capacity-second-build-and-lean-start.patch` (15 files, `afda27605090982ad`) | apply 1 min; native build and Rust tests not measured, expect hours: row 16 rebuilds up to 3,300 packages | No norm build running or waiting; a native build slot; disk above the reserve. Row 16 last |
| 3 | Image growth | `image-growth-remedy.patch` (4 files) | about 5 min | No build that installs dependencies is being started; independent of items 1 and 2 |
| 4 | Idle compaction | none of mine | unknown | I have no patch or note for this item; its owner has to state both |

Checked now: 1b, stage 2, capacity and image growth apply cumulatively on the live tree; without 1b the other three do too. Check again with `git apply --check` in the pause.

## Item 3: a busy image is never interrupted

- The growth takes the whole-image exclusive claim (`withRepositoryCacheImageExclusiveV1`). That claim is a lease on `native-fixed-image:<directory>` (`🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧱️fixed/🟦️.ts`, `withExclusiveMaintenance`): it closes only its own readers and waits for everyone else's shared claims. It cannot revoke them.
- The growth itself renames a new capacity anchor and receipt into place; it detaches nothing and moves or deletes no content (`.../📁️directory/📈️grow/🟦️.ts`, `growNativeDirectoryV1`).
- Bounded: `admission.growth.maximumWaitMilliseconds` = 120,000 ms (new; the committed code used the ordinary 30 minutes). It announces the wait, then on giving up says in English and German that no running build was interrupted and to run the command again; the original capacity refusal is then thrown.
- Test `🪴️image-growth/🧪️tests/busy.test.ts`: with a shared claim held, the exclusive claim gives up and the holder keeps its claim. It tests the lease, not a full growth against a running build.
- While it waits, later openings of the same image can queue behind it for part of that time (writer preference of the lease queue).

The patch is the committed growth of `d9a463a0f42c` plus that bound and its two messages, the leftover line of `removal-only.test.ts` fixed. Scratch copy: image-growth tests 2, 2, 3, 2, 1, 2, 3 and dependency-concurrency tests 4, 5, 4, 1, 2 pass, none fails.

## Coordinator additions (22 December, evening)

1. Registry rows: `din16798-registry-rows-2026-12-22.json` (`unoccupied.nonresidential-min`, `unoccupied.purge-window`; NOT `co2-emission.bedroom`), the DIN V 18599 rows (0.7, 1.1, 0.05, 0.5, medium heat capacity, 1.0) and any other collected rows. Rebuilds compliance for all norms, so all at once.
2. Refresh the registry in `~/norm-frozen` afterwards and tell DIN EN 16798 (its step 5 waits for it).
3. Idle compaction is `repo --language=en cache gc --idle` (about 13 GiB, needs no running build; a dry run at 18:52 was refused by the busy machine).
4. Stage 1b stays out: it needs the user's decision on replica publication.
5. After the shared job fixes: repeat copy, paste and export checks in the norm apps.
6. Schema generation: `🌎️hub/🧩️compositions/📕️norm/🧩️extensions/📒️energy/🧩️component/🔣️.json` holds stale copies of the DIN V 18599 examples `noncompliant-detached` and `cooled-office` (data changed on 22 December). Regenerate it in the one schema generation, not separately.
   - **DIN V 18599, already in live:** `din18599-document-contract-shared.patch` (one count in `document-contract`, 80 to 81). Do not apply it again. The four DIN V 18599 patches below were recut on 23 December after large run 4 and need it. Existing buildings now has 403 files, limits 16.
7. DIN V 18599, field for existing buildings, before that schema generation: `git apply din18599-existing-building.patch` (402 files, this norm only), then `git apply din18599-existing-building-shared.patch` (3 shared files: mutation list v2, one count, and the sample and counts of `document-contract`). Both rebuilt on 23 December, 06:20: the two shared tests VDI 3805 found red are green. Seconds to apply. No norm build may be syncing. Cargo has not compiled it, so run `test-small` and `test-large` for DIN V 18599 afterwards. Details: `norm-din18599-2026-12-22.md`, "Existing-building field".
   - DIN V 18599, stated zeros: `git apply stated-zeros-din18599.patch` (108 files, 3 of them shared test lists), directly after `stated-zeros-shared.patch`; needs both patches above. Step for `build-pause.ts`: `patch("stated-zeros-din18599", "DIN V 18599", "stated-zeros-din18599.patch", { needs: ["din18599-shared", "stated-zeros"] })`. It adds dependencies on `semio-s-plugin-norm-compliance` to five crates. Our own `Cargo.lock` is in the patch; these four also list the crates and are not: `✏️s/Cargo.lock`, `✏️s/🔌️plugins/📕️norm/🏭️bridge/Cargo.lock`, `✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock`, `🌎️hub/Cargo.lock`. The VDI 3805 patch leaves them out too, so refresh them once after both. Details: `norm-din18599-2026-12-22.md`, "Stated zeros".
   - DIN V 18599, limits without a proven basis (23 December): `din18599-limit-rows.py` before `registry-tables`, then `din18599-limits-shared.patch` and `din18599-limits.patch` after `stated-zeros-din18599`. All three or none. Not compiled. Steps for `build-pause.ts`:
     - `rows("rows-din18599", "DIN V 18599", "22 registry rows", () => [`${NDP}/🔣️.json`], (run) => sh([VENV, "-B", join(NOTES, "din18599-limit-rows.py"), run.root, "--write"], run.root))`
     - `patch("din18599-limits-shared", "DIN V 18599", "din18599-limits-shared.patch", { needs: ["rows-din18599"] })`
     - `patch("din18599-limits", "DIN V 18599", "din18599-limits.patch", { needs: ["stated-zeros-din18599", "din18599-limits-shared"] })`
   - DIN V 18599, README in both languages: updated after the pause (23 December, 17:00).

## Disk, 22 December 20:07

- Retired lane `pa8bbe` (+7 GiB) and compacted `~/.l/3f08/x/p-16c1dec9` (7.9 to 3.9 GiB). Free: 26 GiB.
- Fallbacks, allowed below 12 GiB free for lanes or images idle for more than 45 minutes, both refuse a held one and never force a detach:
  - `bun tooling-slot-scripts/retire-idle-lane.ts <lane> [--go]`
  - `bun tooling-slot-scripts/compact-idle-image.ts <image directory> [--go]`
- Pending, in a build pause (or earlier below 9 GiB free and only on the coordinator's word): compact `.cache/b/d` (about 6 GiB). Every repo command loads its dependencies from `.cache/b/d/m`, so nothing may start during the few seconds without the mount. From the repository root:
  `bun "<ticket>/tooling-slot-scripts/compact-idle-image.ts" .cache/b/d --go`

## Time-budget tests that debug runs skip

They measure the time budgets of a release build, so a debug run reports them as `ignored`. **Ignored is not passed:** the budgets count as unproven until the release run executes the test by name.

| Norm | Crate | Test | State |
|---|---|---|---|
| VDI 3805 | `semio-s-artifact-norm-vdi3805-editor` | `latency_bench::the_realtime_gates_hold_on_a_scaled_document_and_the_report_is_written` | not yet run in release. It passed once in debug (2,210 s, run `20261222T183059937Z-86608-v34f71`), before the later changes |
| EN 1998 | `semio-s-artifact-norm-en1998-editor` | `latency_bench::the_realtime_gates_hold_on_a_scaled_document_and_the_report_is_written` | not yet run, neither in debug nor in release |
| EN 1999 | `semio-s-artifact-norm-en1999-editor` | `latency_bench::the_realtime_gates_hold_on_a_scaled_document_and_the_report_is_written` | not yet run, neither in debug nor in release |
| EN 1999 | `semio-s-artifact-norm-en1999-scene` | `unit::projecting_a_thousand_members_stays_interactive` (limit 2.0 s, unchanged) | passed in debug against a wider debug limit of 10 s, time not recorded (run 20261222T102701774Z-96097-e5t330); not yet run in release |
| DIN V 18599 | `semio-s-artifact-norm-din18599-editor` | `latency_bench::the_realtime_gates_hold_on_a_scaled_document_and_the_report_is_written` | not yet run, neither in debug nor in release |
| EN 1991 | `semio-s-artifact-norm-en1991-scene` | `projecting_a_thousand_floors_stays_interactive` (scene unit tests; limit 1.0 s, unchanged) | not yet run in release. In debug it took 1.49 s and failed (run `20261222T100150320Z-51715-bu8qx9`). If release exceeds 1.0 s too, the EN 1991 session looks for the cause |
| EN 1991 | `semio-s-artifact-norm-en1991-editor` | `latency_bench::the_realtime_gates_hold_on_a_scaled_document_and_the_report_is_written` | not yet run in release |
| DIN EN 16798 | `semio-s-artifact-norm-din16798-editor` | `latency_bench::the_realtime_gates_hold_on_a_scaled_document_and_the_report_is_written` | not yet run, neither in debug nor in release |
| DIN EN 16798 | `semio-s-artifact-norm-din16798-scene` | `unit::projecting_a_thousand_rooms_stays_interactive` (limit 5.0 s, unchanged) | current state not yet run. On 28 November it took 0.11 s with `--configuration=prototype` (`din16798-tests-2026-11-28.md`) |
| EN 1994 | `semio-s-artifact-norm-en1994-editor` | `latency_bench::the_realtime_gates_hold_on_a_scaled_document_and_the_report_is_written` | not yet run, neither in debug nor in release |
| EN 1993 | `semio-s-artifact-norm-en1993-editor` | `latency_bench::the_realtime_gates_hold_on_a_scaled_document_and_the_report_is_written` | not yet run, neither in debug nor in release |
| EN 1993 | `semio-s-artifact-norm-en1993-scene` | `unit::projecting_a_thousand_members_stays_interactive` (limit 2.0 s, unchanged) | not yet run, neither in debug nor in release |
| EN 1992 | `semio-s-artifact-norm-en1992-editor` | `latency_bench::the_realtime_gates_hold_on_a_scaled_document_and_the_report_is_written` | not yet run in release |
| EN 1992 | `semio-s-artifact-norm-en1992-editor` | `remedy_latency::the_bounded_remedy_search_and_the_member_drag_preview_hold_the_live_budget` (cold 1,000 ms, commit 400 ms, drag 12 ms) | not yet run in release |
| EN 1995 | `semio-s-artifact-norm-en1995-editor` | `latency_bench::the_realtime_gates_hold_on_a_scaled_document_and_the_report_is_written` | not yet run, neither in debug nor in release |
| EN 1995 | `semio-s-artifact-norm-en1995-scene` | `unit::projecting_a_thousand_members_stays_interactive` | debug 2612 ms against 2000 ms (run 20261222T234253761Z-54045-def7x6); not yet run in release |
| EN 1990 | `semio-s-artifact-norm-en1990-scene` | `projecting_a_thousand_members_stays_interactive` (scene unit tests; limit 2.0 s, unchanged) | not yet run in release |
| EN 1990 | `semio-s-artifact-norm-en1990` | `a_member_row_unit_of_a_thousand_wired_members_stays_within_the_commit_budget` (compliance report tests; limit 400 ms, unchanged) | not yet run in release |
| EN 1990 | `semio-s-artifact-norm-en1990` | `a_thousand_member_rows_share_one_gate_evaluation_within_the_cold_budget` (compliance report tests; limit 100 ms, unchanged) | not yet run in release |
| EN 1990 | `semio-s-artifact-norm-en1990-editor` | `latency_bench::the_realtime_gates_hold_on_a_scaled_document_and_the_report_is_written` | not yet run in release |
| DIN 4108 | `semio-s-artifact-norm-din4108-editor` | `latency_bench::the_realtime_gates_hold_on_a_scaled_document_and_the_report_is_written` | not yet run, neither in debug nor in release |
| DIN 4108 | `semio-s-artifact-norm-din4108-scene` | `unit::projecting_a_thousand_elements_stays_interactive` (limit 5.0 s, unchanged) | not yet run, neither in debug nor in release |
| ISO 16757 | `semio-s-artifact-norm-iso16757-scene` | `unit::a_thousand_objects_project_within_the_budget` (limit 30 s, unchanged) | not yet run, neither in debug nor in release |
| EN 1996 | `semio-s-artifact-norm-en1996-editor` | `latency_bench::the_realtime_gates_hold_on_a_scaled_document_and_the_report_is_written` | not yet run in release |
| EN 1996 | `semio-s-artifact-norm-en1996-scene` | `projecting_a_thousand_walls_stays_interactive` (scene unit tests; limit 4.0 s, unchanged) | not yet run in release. In debug it took 5.69 s and failed (run `20261223T015957313Z-1031-x85xbk`) |

**New from the release state on: every norm's bench also checks the scene.** `measure` compares the entities of the live scene with those of the full one by kind and id after each commit, not only their number. A difference fails the bench in release and in debug and names the first differing ids; until now it was only written to the JSON report as `scenesAgree`. A norm may therefore fail here for the first time: that is a fault of its live scene, not of the time budget. Shared file `🖥️app-surface/🧪️tests/⏱️latency-bench/🦀️.rs`, not in `~/norm-frozen`, not compiled. Run its own tests first: `semio-s-plugin-norm-app-surface`, filter `latency_bench::tests`.

EN 1996, 1998 and 1999 use the same `release_only` switch; their sessions add their own row.

## DIN V 18599: "none" for hot-water losses (withdrawn, 23 December)

**Withdrawn:** the common `statedZeros` list is accepted and covers this case. Do not implement the section below; it is kept only for its reasons.

**Problem:** the document cannot say whether a storage or distribution loss of 0 is meant or forgotten. Q_P therefore stays `unverifiedBasis` for a house that really has no storage tank or no distribution pipes.

**Proposal:** make `dhw.storageLossKwhA` and `dhw.distributionLossKwhA` optional, as `transparentAreaRatio` already is. Empty means not entered: `unverifiedBasis`, field named. An entered 0 means none and counts. The editor shows "not entered" and offers "none", in both languages. New documents start empty.

| Cost | Count |
|---|---|
| Files of this norm that name the storage loss | 294: 260 mutation fixtures, 34 others |
| Mutation fixtures and the 5 example files | should stay valid, because they hold numbers |
| Files to write by hand | up to 29: schema and its Rust, TypeScript, GraphQL and proto twins, diff, SQLite schema with codecs and admission (null cells, bit columns), balance, checks, editor, oracle, tests |
| New mutation, taxonomy row, protocol record | none expected: `specify-dhw-system` carries the whole hot-water system |
| Also | hub copies through the schema generation, then `test-small` and `test-large` |

**Order:** after the existing-building patch, because both change the same schema, diff and SQLite files. A separate choice field ("none" or "entered") would be the dearer way: required in every document, so it would also change the fixtures.

**If declined:** nothing breaks. The result stays cautious for such houses.

## EN 1994: tube shape of filled columns (schema change, added by the EN 1994 session)

One item for the schema generation: `CompositeColumn.tubeShape` (`square` or `circular`, no default). Not written yet, there is no patch. Scope and affected files: `norm-en1994-2026-12-22.md`, section "Open items". Until then the filled-column rows say that the comparison assumes a square tube.

## EN 1999: weld direction of a connection (schema change, added by the EN 1999 session)

615 files: 610 of this norm, 4 shared, 1 target spec (`en1994-en1999-target.md`, row A-83 removed). Re-cut 23 December on the ordered lengths and the corrected README count (41 failing checks before the archive, 33 after it) and on the bounded loops, SHA-256 `431cfc46073503287b5c8f579502f72bc1a9e2677e79b16585c3f4cab05088b2`; it also carries the second half of that change (see `norm-en1999-2026-12-22.md`). New required field `direction` on `connections[].welds`, new mutation `change-conn-welds-direction`. Not compiled.

1. **Precondition:** no norm sync running. The EN 1999 `test-small` run now stands in `norm-queue-after-pause.txt`, so it tests the state after these steps, not the one before. Apply before the one schema generation. Apply after the DIN V 18599 patches, because `git apply` needs their surrounding lines unchanged.
2. Unpack `en1999-weld-direction.tar.gz` (this ticket folder, since 23 December) into an empty folder. `build-pause.ts` does this and step 3 itself (step `en1999-weld`).
3. `python3 apply.py` reports only; `python3 apply.py --go` writes. Seconds.
4. **Shared files, merged by entry:** mutation leaf taxonomies v1 and v2 (one row each), `norm.json` of the DSL schema document index (one line), and `familyCounts.en1999` in the `payload-bindings` cases (now 219 to 220). That count is derived from the merged edit rules, the list its test counts, so it stays right if EN 1999 gets another mutation first. After writing, it is compared with the mutation schema and taxonomy v2; a difference is printed and ends with exit 1, with the files already written. Entries of other norms stay. It refuses, and then writes nothing at all, only when both sides changed the same entry or the same lines differently.
5. **Step `reads-en1999`: `en1999-reads.patch`** (`git apply` from the repository root, 18 files of EN 1999 only, SHA-256 `c0ae2a6656b54b766e4a6d4c7dd79293ee5bb12e47c5abb22991929961c22fe8`). The program and its four oracles read the 74 rows from the registry, and each check cites the rows it rests on. Values, statuses and utilisations stay the same.
   - **Needs** `en1999-weld` (the patch is cut on the state after the weld archive) and `registry-tables` (without the rows the program gets no value and the oracles stop on an unknown id).
   - **Place:** the manual step stands before `en1999-weld`; its replacement must stand directly after it. Line for `build-pause.ts`:
     `patch("reads-en1999", "EN 1999", "en1999-reads.patch", { needs: ["en1999-weld", "registry-tables"] }),`
   - **Do not confirm the partial factors of EN 1999 after this step alone.** Shear, torsion, web shear buckling, patch load, block tearing, the plate beside a weld and fatigue use none of the 74 rows. Their rows come with the next step.
   - **Second set, steps `rows-2-en1999` and `reads-2-en1999`:** `en1999-registry-rows-2-2026-12-23.json` (102 rows, all unverified, SHA-256 `7efd002474ca0154d3d27588b0a9c4581c3e7f623173af3fa22088f01b20c59f`) and `en1999-reads-2.patch` (26 files of EN 1999 only, SHA-256 `4e94fbf5f4cb0ab5476bccec33f8ddca91179ba8ccb97264481a8fa98505f9c3`). The checks above read and cite them, and a test holds the closing law. Values stay the same; only fatigue without an entered `m2` changes, no example is affected. Both steps are in `build-pause.ts`:
     - directly after `rows-en1999`: `rowFile("rows-2-en1999", "EN 1999", "en1999-registry-rows-2-2026-12-23.json"),`
     - directly after `reads-en1999`: `patch("reads-2-en1999", "EN 1999", "en1999-reads-2.patch", { needs: ["reads-en1999", "rows-2-en1999"] }),`
   - **Step `m2-row-en1999`: `en1999-m2-row.patch`** (one registry row, SHA-256 `89e61618b7a44c139b61d370daaeffd689883c0612412f970573a884f5a6180f`). Row `ndp.en1999.a-40.1` now names EN 1999-1-3, clause 6.2.1 (recollection) and asks whether m2 = m1 + 2 is stated, so the print checklist lists it beside N_D. It named DIN EN 1999-1-1/NA, 3.4. No check reads the row. Must run before `registry-tables`; line for `build-pause.ts`, directly after `rows-2-en1999`:
     `patch("m2-row-en1999", "EN 1999", "en1999-m2-row.patch"),`
     Run `print-checklist.py` after the pause; before it, the list still shows the old place.
   - **Partial factors:** confirm them only after `reads-2-en1999` is in and its Rust tests, the closing law included, have passed.
6. **Step `bounds-en1999`: `en1999-length-bounds.patch`** (`git apply` from the repository root, 13 files of EN 1999 only, SHA-256 `c72b7a1e23c77e836bafdbe088c856f311a33b3d429266d4a958ae8da28ba466`). Member `length` and sheet `span` get the schema range above 0 up to 10,000 m, in the snapshot, the two change mutations and their TypeScript twins; the checks refuse a larger value by its field name. `durationS` of a fire scenario gets above 0 up to 14,400 s (4 h); a longer duration stays an open row, because the limit is our model's.
   - **Needs** `en1999-weld`. Independent of `reads-en1999` and `reads-2-en1999`; both orders apply. Must run before the schema generation.
   - Line for `build-pause.ts`, after `reads-en1999`:
     `patch("bounds-en1999", "EN 1999", "en1999-length-bounds.patch", { needs: ["en1999-weld"] }),`
7. Then regenerate the two `.pack.semio` examples (`REGEN_EN1999_ASSETS=1`), run the schema generation, and run `test-small` and `test-large` for EN 1999.
8. **After the first small runs, not in the pause: `en1999-row-parts.patch`** (`git apply` from the repository root, the registry JSON only, SHA-256 `64326ec6bc0fa66417ed36ae1ef6eedbdc17222b5b63a92226619945cd9619e0`). Corrects document, part or clause of 24 EN 1999 rows; ids, values and statuses stay the same. Cut from live of 23 December and tested on the state after all pause steps.
   - Then regenerate the tables, from the repository root, `N` being `✏️s/🔌️plugins/📕️norm/⚖️compliance/📜️annex-and-tables/🔖️ndp`: `python3 -I -B "$N/🏭️codegen/🐍️.py" "$N/🔣️.json" "$N/🗃️table.rs"`, and once more with `--check`.
   - Then run `print-checklist.py`. The change rebuilds the compliance crate for every norm, so apply it together with other registry changes.

Tested on a throwaway copy with `din18599-existing-building-shared.patch` applied first and a foreign entry next to ours in `norm.json`: only our entries were added, a second run changed nothing, and an artificial conflict left every file untouched.

## EN 1998: factor 0.8 on q and modal analysis (added by the EN 1998 session, 23 December)

The registry slot for the two rows is granted by the coordinator. Folder for both patches: the EN 1998 subset folder `✳️any`. Only this norm and the registry change; the schema fields of step 4 also change the hub copies. The checks and drawings have not been compiled.

1. **Precondition:** a green EN 1998 `test-small` for the state before these steps, its golden files compared, no norm sync running.
2. **Registry, nine rows** (two of the first patches, seven limits of 23 December): `en1998-registry-rows.py` (dry run: 9 rows added, 1 changed or removed), then `--write`, then the registry generator with `--check` first. Rows, both unverified: `ndp.en1998.en1.q.elevation-irregularity` (0.8) and `ndp.en1998.en1.modal.independent-period-ratio` (0.9). Together with the other collected rows, because it rebuilds compliance for all norms.
3. `patch -p1 < en1998-q-factor.patch` (5 files). Not before step 2: the program stops on an unknown registry id.
4. New fields and the "(0 = none)" labels: `git apply en1998-schema-fields.patch` from the repository root (step `en1998-fields`). After `en1999-weld`: both add rows to the same shared lists.
5. `patch -p1 < en1998-modal.patch` (22 files). Not before step 4: it needs `buildings[].analysisMethod`.
6. From the repository root, after `stated-zeros` and `number-classes`: `en1998-rules.patch`, then `stated-zeros-en1998.patch`. Not in `build-pause.ts` yet. Lines for it, directly after `number-classes`:

   ```ts
   patch("en1998-rules", "EN 1998", "en1998-rules.patch", { needs: ["en1998-modal", "stated-zeros", "number-classes"] }),
   patch("stated-zeros-en1998", "EN 1998", "stated-zeros-en1998.patch", { needs: ["en1998-rules"] }),
   ```

   The step `en1998-fields` also needs `needs: ["en1999-weld"]`.
7. One outcome document with `mrs`, the spec-trace generator, the twins, then `test-small` and `test-large` for EN 1998. The binary example `🏢️seismic-rc-frame/🎒️.pack.semio` has to be written again by a Rust run.

## EN 1995: tension classes T14, T22 and T30 of EN 338 (added by the EN 1995 session, 23 December)

The oracle case file holds these three classes, the norm does not know them. Until step 3, `oracle_wiring::evaluators_reproduce…` of EN 1995 stays red with exactly 3 gaps.

1. **Registry, 36 rows, entered `unverified` (they rest on blue-prints 0.8.0 only, kept as evidence text; EN 338 itself was not read):** `en1995-registry-rows.py <repository root>` from the shared notes folder of the session group (dry run: 36 rows added; 33 of the values also compared with the oracle cases, no difference), then `--write`, then the registry generator with `--check` first.
   **Since 23 December, 10:10: 127 rows** (`build-pause.ts` counts them; new: `ndp.en1995.bridge.damping`, `ndp.en1995.bridge.damping-joints`). The script also adds the 91 unverified rows of `en1995-registry-rows-2026-12-23.json` (numbers that stand in the EN 1995 code only). Script and JSON lie side by side in the ticket and in the notes folder. Dry run on a copy: 4200 entries. Live does not read the new rows yet; `en1995-reads.patch` (step `reads-en1995`) does, after `registry-tables`.
2. Not before step 1, because the program stops on an unknown registry id: the classes in `CLASSES` (`📚️strength-tables`), in the choices of the `class` input and in the enum `StrengthClass` of the snapshot. The enum is a schema change, so it belongs before the one schema generation. **Written on 23 December: `en1995-tension-classes.patch` (14 files, slot `en1995-classes`, built on `reads-en1995`).** The TypeScript, GraphQL and Protobuf twins are not in it; the schema generation has to write them. The classes stand after `clt100`, so existing enum numbers and binary documents do not change.
3. `test-small` and `test-large` for EN 1995.

## EN 1991: "(0 = none)" in the schema labels (added by the EN 1991 session, 23 December)

Text only: no field, type or bound changes. The labels in Rust already say it in live; these are the ones in the schema files. Paths relative to `en1991/🏅️standards/🔖️1/🪆️subsets/✳️any`. Patch: `en1991-zero-labels.patch` (5 files, fills the waiting step `labels-en1991`); it applies to live and after `area-en1991`.

1. **Precondition:** the EN 1991 `test-small` run has ended; before the one schema generation.
2. **Together, or the test `the_input_bounds_are_the_bounds_of_the_snapshot_schema` fails:** `RoofArea.driftObstructionHeight` in `🧬️schema/📸️snapshot/🔣️.json` and the entry `driftObstructionHeight` in `🧬️schema/💡️inferences/🚂rail-silo/🧾️input-bounds/🦀️.rs` both become `Height of the drift obstruction (0 = none)` / `Höhe des Verwehungshindernisses (0 = kein Hindernis)`.
3. In `🧬️schema/🧬️mutations/…/🧬️schema/🔣️.json`, add the same note to the value label: `change-roof-drift-obstruction-height` (0 = none / 0 = kein Hindernis), `change-linear-temperature-gradient` (0 = none / 0 = keiner), `change-silo-eccentricity` (0 = none / 0 = keine).
4. Run the schema generation once with the others, then `test-small` and `test-large` for EN 1991.

## EN 1992: "not entered" state for the lapped share (proposal of the EN 1992 session, 23 December, not decided)

Problem: `lapShare` 0 means "no lap in the layer" (3D scene, bond diagram, built-in office frame). A forgotten share looks the same; the lap check then uses α6 = 1.0, the most favourable value, instead of up to 1.5.

Proposal: `lapShare` becomes required and nullable, like `stirrups` or `fire`. `null` = not entered: the lap check stays `unverifiedBasis` and names the field (a lap too short even with α6 = 1.0 fails). 0 = no lap, as today.

Cost, counted by file name and text search on 23 December:

- Snapshot schema, then the generated twins (TypeScript, GraphQL, Protobuf) of snapshot, diff and mutation.
- By hand in Rust: snapshot model, diff, the mutation `change-bar-layer-lap-share` with its inverse, text and SQLite codecs, field description and signature window of the editor, input bounds, lap check, bond diagram and 3D members. 17 Rust files name the field.
- SQLite: the column must accept NULL; also the TypeScript codec.
- Outcome oracle, one new example document, tests.
- 392 JSON files name the field. They hold a number, so they stay valid; only documents that should show "not entered" change.
- Rust: rebuild of the EN 1992 model crate and everything that depends on it (`test-small` and `test-large`).

Precondition: first green Rust run of EN 1992 on the present state. Without the change nothing is wrong in a complete document; only a forgotten share stays unnoticed.

## EN 1997: "(0 = none)" on the lateral head load of a pile (added by the EN 1997 session, 23 December)

Text only: no field, type or bound changes. The two labels in Rust (field label, name of the mutation) already say it in live; no test compares them with the schema. Paths relative to `en1997/🏅️standards/🔖️1/🪆️subsets/✳️any`. Patch: `en1997-zero-labels.patch` (fills the waiting step `labels-en1997`); `git apply --check` passes on live.

1. **Precondition:** the EN 1997 `test-small` run has ended; before the one schema generation.
2. `Pile.lateralHeadLoad` in `🧬️schema/📸️snapshot/🔣️.json` and the value label in `🧬️schema/🧬️mutations/🔄️change-pile-lateral-head-load/🧬️schema/🔣️.json` both become `Lateral head load H (0 = none)` / `Horizontale Kopflast H (0 = keine)`.
3. Run the schema generation once with the others, then `test-small` for EN 1997.

## EN 1997: registry rows for limits that stand only in the code (added by the EN 1997 session, 23 December)

25 rows, all unverified, in `en1997-registry-rows-2026-12-23.json` (key `buildPause`); none of the ids exists in the registry yet. Live does not read them: the affected checks are already open with a written reason, so nothing is wrong without this step.

1. **Precondition:** the EN 1997 `test-small` run has ended.
2. Add the rows, then run the registry generator.
3. Apply `en1997-registry-reads.patch` (group B, 19 files of EN 1997 only: program, tests, two oracles). Not before step 2: the program stops on an unknown registry id. Step line for `build-pause.ts`, in place of the `manual` line:
   `patch("reads-en1997", "EN 1997", "en1997-registry-reads.patch", { needs: ["registry-tables"] }),`
4. The program and the check-outcome oracle then read and cite all 25 rows. Where a row covers the whole limit, the citation replaces the written reason; where a model assumption remains, the reason stays.
5. Then compile and run `test-small` for EN 1997. The patch is not compiled.

## EN 1997: the precaution conclusion becomes a choice (added by the EN 1997 session, 23 December)

`en1997-precaution-choice.patch`, 40 files of EN 1997 only, group B. The twins are already generated and in the patch.

1. **Precondition:** `reads-en1997` and `labels-en1997` are applied; without them the patch does not fit. Step line, after `labels-en1997`:
   `patch("choice-en1997", "EN 1997", "en1997-precaution-choice.patch", { needs: ["reads-en1997", "labels-en1997"] }),`
2. The schema generation must find nothing to change in EN 1997 afterwards.
3. Then compile and run `test-small` for EN 1997. The patch is not compiled.

## DIN 4108: "(0 if none)" on the three ΔU corrections (added by the DIN 4108 session, 23 December)

Text only: no field, type or bound changes. The editor labels in Rust already say it in live. Paths relative to `din4108/🏅️standards/🔖️1/🪆️subsets/✳️any`. Not written yet.

1. **Precondition:** the DIN 4108 `test-small` run has ended; before the one schema generation.
2. In `🧬️schema/🔣️.json` and `🧬️schema/📸️snapshot/🔣️.json`, append ` (0 if none)` / ` (0, falls keine)` to the labels of `deltaUG`, `deltaUF` and `deltaUR`.
3. The same on the value label in:
   - `🧬️schema/🧬️mutations/📈️change-element-delta-uf/🧬️schema/🔣️.json`
   - `🧬️schema/🧬️mutations/📈️change-element-delta-ug/🧬️schema/🔣️.json`
   - `🧬️schema/🧬️mutations/📈️change-element-delta-ur/🧬️schema/🔣️.json`
4. Run the schema generation once with the others, then `test-small` for DIN 4108.

## Design cases: a missing required input stays open (shared patch, added by the EN 1990 session, 23 December)

Not applied. Two patches, checked with `git apply --check` on the live tree on 23 December; not compiled.

**Fault 1.** A design case whose entry refuses to evaluate (missing input, value outside a table, method without a result) gives one row `<norm>.<entry>.input.<case>` with `notApplicable`. The status is not set in the shared file but in each norm's own catalogue: EN 1990, 1991, 1993, 1994, 1996 and 1998. EN 1992, 1995 and 1997 already answer `unverifiedBasis`.

**Fault 1b.** A case that names an entry the catalogue does not have (`case.unknown.<id>`, and `<norm>.<entry>.unknown` in the norms' own function) also gives `notApplicable`. Coordinator's decision, 23 December: `unverifiedBasis`, naming the entry. EN 1995 and EN 1997 already do this in their own function.

**Fault 2.** The shared bounds accept 0 for every input whose range starts at 0. Nothing marks the inputs whose 0 has no meaning.

### `design-case-open-refusal-shared.patch` (8 files)

- `⚖️compliance/🗣️reasons/🦀️.rs`: new function `refused`. The row becomes `unverifiedBasis`, keeps the reason in both languages and gets one advisory remedy per declared input the reason names. Only reasons with a code `annex.*` stay `notApplicable`: the German annex rules the method out.
- `⚖️compliance/🧰️design-case/🦀️.rs`: marker `.needed()` on an input and `CaseIssue::Zero`. A marked input entered as 0 adds an open row that names it. Rows that fail keep failing; no status is changed after `build()`. `input_target` gives the path of an input that is not entered yet.
- The same file, unknown entry: the row becomes `unverifiedBasis`, names the entry in both languages and gets an advisory remedy on `cases[id=…].entryId`.
- Tests: 1 for `refused`, 3 for the marker, the existing unknown-entry test changed to the new status, name and remedy; 6 value vectors in the shared fixture, computed independently by the Python oracle (run on the patched copy: passes); 3 lines in the feature file.
- **Alone it changes one expected value:** its own unknown-entry test. No norm calls `refused` yet and no input is marked. No stored document of a norm names an unknown entry, except the EN 1993 binary round-trip case `M-01`, which is only written and read back, not evaluated.

### `design-case-open-refusal-norms.patch` (15 files, needs the first patch)

The norm sessions still change their test files, so this patch goes stale (EN 1993 and EN 1994 on 23 December). Cut both patches again right before applying: `X=<empty scratch folder> P="✏️s/🔌️plugins/📕️norm" T=<ticket folder> python3 design-case-open-refusal-patch.py` from the repository root. It reads live, writes only the two patch files, and stops if an expected text is missing.

One changed expression in each of the six catalogues for refusals, one in EN 1990, 1991, 1992 and 1996 for the unknown entry, and the expected values. Counted from the test sources, not from a run:

| Norm | Test lines changed | Rows with a new expected status |
|---|---|---|
| EN 1990 | 2 | 8 rows of `characteristic-actions.json`; every entry with inputs, evaluated empty |
| EN 1991 | 2 | the unknown entry `E99.99`; every entry with inputs, evaluated empty, except E2.03 and E2.14 (not in the test) and E12.02 and E12.04 (stay `notApplicable`, annex) |
| EN 1993 | 6, and 6 strings in `table-8-10.json` | 95 rows without expected results in `table-8-1` to `8-9`, 3 rows in `table-8-10`, 2 single cases |
| EN 1994 | 8 | 5 rows of `insulating-encasement.tsv`, 6 single cases |
| EN 1996 | 1 | 1 |
| EN 1998 | 10 | 10 single cases. Its fixture rows "outside" are proper results of the entry and stay `notApplicable` |
| EN 1992 | 0 | 0; the unknown-entry row changes in code, no test expects it |
| EN 1995, 1997, 1999, DIN 4108 | 0 | 0 |

No outcome row (`check-outcome` feature) of these six norms contains such a row. EN 1996 also evaluates its walls through the catalogue: a refusal there now shows as open in the document report. No stored expectation was found for that; the run has to confirm it.

### Marking the inputs: each norm decides in the build pause

The list below has every catalogue input whose range starts at 0: 243 in nine norms, 122 of them to decide. EN 1996 and EN 1999 have none. It comes from a text search of the input vocabularies on 23 December; the sorting follows the labels and is a proposal, not a decision.

How each session works through its part:

- 0 has no meaning for this input: append `.needed()` to its row in `📚️inputs` (DIN 4108: in the entry's own file) and the same marker in the JSON twin where there is one. An entered 0 then gives an open row that names the input.
- 0 is a real value: leave it unmarked and tick it off with "0 is valid".
- 0 means "none": leave it unmarked and say so in the label, in both languages.
- A norm that already handles the 0 itself must not add the marker as well: the case would get two rows for the same gap.
- Example values and fixtures with an entered 0 change when an input is marked. Count them before marking.

#### DIN 4108: 14 to decide

- [ ] `test_volume` Heated or cooled air volume (G26-01,G26-03,G26-04)
- [ ] `test_volume` Heated or cooled air volume (G26-02)
- [ ] `test_pressurisation` Measured airflow at +50 Pa
- [ ] `test_depressurisation` Measured airflow at −50 Pa
- [ ] `test_area` Envelope area of the tested subject (G26-02,G26-03,G26-04)
- [ ] `material_pressure` Measured pressure difference (Pa)
- [ ] `material_flow` Measured sample airflow (m³/h)
- [ ] `material_area` Measured sample area (m²)
- [ ] `mould_day_1` Day 1 above 80% surface humidity
- [ ] `mould_day_2` Day 2 above 80% surface humidity
- [ ] `mould_day_3` Day 3 above 80% surface humidity
- [ ] `mould_day_4` Day 4 above 80% surface humidity
- [ ] `mould_day_5` Day 5 above 80% surface humidity
- [ ] `joist_roof_absorptance` Short-wave absorptance of the waterproofing, from 0 to 1

#### EN 1990: decided, no marker

- [x] `q_probability` Fractile probability for annual maxima (E90.08): unmarked. The entry refuses 0 itself where the value is used (Gumbel annual maxima), and `design-cases` turns that refusal into an open row. For the other bases the value is not used, so a marker would open cases without a reason.

#### EN 1991: 10 to decide

- [ ] `p` Annual probability p
- [ ] `p_d_h` Probability of damage per hazard (E17.07)
- [ ] `p_h` Probability of the hazard (E17.07)
- [ ] `rail_fatigue_speed` Maximum permitted vehicle speed (E2.21.1)
- [ ] `rail_hslm_b_span` Span for Figure 6.14 (E2.22.1)
- [ ] `rail_aero_enclosed_length` Length of the track enclosure (E2.18.4)
- [ ] `bb_use_chi` Occupancy combustion efficiency χ for BB.1 (E12.03)
- [ ] `bb_occupant_failure` Occupant fire response failure probability p_2,1 (E12.03.1)
- [ ] `bb_brigade_project` Fire brigade failure p_2,2 for project-specific response (E12.03.1)
- [ ] `bb_project_failure` Independently substantiated annual target failure probability p_f (E12.03.1)

The label says what 0 means, need no marker: `alarm`, `heat_detection`, `offsite_brigade`, `onsite_brigade`, `safe_access`, `smoke_detection`, `sprinkler`, `terrain`, `water_supplies`, `coast`.

#### EN 1992: 1 to decide

- [ ] `rho1` Share ρ_1 of lapped bars within 0.65 l_0

Yes/no inputs, 0 = no, need no marker: `air_entrained`, `approval`, `at_laps`, `beta_computed`, `box`, `brittle_partitions`, `circular`, `cracked`, `decompression`, `dense_reinforcement`, `direct_support`, `fatigue`, `full_discontinuity`, `grout`, `imposed_only`, `inclined`, `isolated`, `narrowing`, `nonlinear_creep_proven`, `precast`, `prestressed`, `prestressed_bonded`, `pure_tension`, `restraint`, `slab`, `special`, `splitting_reinforcement`, `tension_flange`, `thin_early_age`, `transient`, `welded`.

The label says what 0 means, need no marker: `tension_share`, `class`.

#### EN 1993: 78 to decide

- [ ] `beta_b` Reduction factor βB (interlock shear transfer)
- [ ] `a_web` Web area ratio a = (A − 2 b tf)/A ≤ 0.5
- [ ] `m_f_rd` Flange moment resistance Mf,Rd
- [ ] `k_b` Bedding coefficient kb
- [ ] `hot_spot_angle` Weld toe angle for details 3 to 7 (C93-16)
- [ ] `lattice_beta` Joint width parameter β (C93-17)
- [ ] `lattice_gamma` Chord slenderness parameter γ (C93-17)
- [ ] `lattice_tau` Wall thickness ratio τ (C93-17)
- [ ] `lattice_angle` Brace angle θ (C93-17)
- [ ] `node_t0` Chord wall t₀ (C93-25)
- [ ] `node_ti` Brace wall tᵢ (C93-25)
- [ ] `node_chord_width` Chord width b₀ or diameter d₀ (C93-25)
- [ ] `node_chord_height` Rectangular chord depth h₀ (C93-25)
- [ ] `node_brace_width` Brace width bᵢ or diameter dᵢ (C93-25)
- [ ] `node_angle` Diagonal angle θ (C93-25)
- [ ] `node_gap` Gap g (C93-25)
- [ ] `node_overlap` Overlap ratio q/p (C93-25)
- [ ] `node_beta` Pinned model parameter β (C93-25)
- [ ] `node_gamma` Pinned model parameter γ (C93-25)
- [ ] `deck_open_thickness` Plate thickness (C93-19)
- [ ] `closed_web_thickness` Cross-girder web thickness (C93-21)
- [ ] `closed_splice_thickness` Splice plate thickness (C93-23)
- [ ] `closed_weld_rib_thickness` Rib wall thickness (C93-24)
- [ ] `closed_weld_throat` Weld throat thickness (C93-24)
- [ ] `closed_weld_gap` Root gap (C93-24)
- [ ] `closed_weld_root_face` Root face (C93-24)
- [ ] `hollow_wall` Wall thickness t (C93-26)
- [ ] `hollow_diameter` Tube diameter for detail 1 (C93-26)
- [ ] `hollow_slot_angle` Slot detail angle α (C93-26)
- [ ] `hollow_weld_dimension` Weld dimension for the reinforcement ratio (C93-26)
- [ ] `hollow_reinforcement` Weld reinforcement height (C93-26)
- [ ] `hollow_attachment_width` Attachment width along the stress (C93-26)
- [ ] `weld85_length` Dimension ℓ in the detail sketch, or cover length for detail 6 (C93-27)
- [ ] `weld85_plate` Loaded plate thickness t (C93-27)
- [ ] `weld85_cover` Cover-plate thickness tc (C93-27)
- [ ] `weld85_intermediate` Intermediate plate thickness (C93-27)
- [ ] `weld85_misalignment` Load-carrying plate misalignment (C93-27)
- [ ] `weld85_end_distance` Weld end distance from plate end (C93-27)
- [ ] `weld85_reinforcing_length` Reinforcing end-weld length (C93-27)
- [ ] `weld85_slope` Cover-plate end slope rise to run (C93-27)
- [ ] `weld85_penetration` Ring-flange butt-weld penetration fraction (C93-27)
- [ ] `weld85_root` Equivalent transverse weld throat stress range per Clause 5 (C93-27)
- [ ] `weld84_length` Attachment dimension L or ℓ shown for the selected detail (C93-28)
- [ ] `weld84_thickness` Longitudinal attachment thickness (C93-28)
- [ ] `weld84_height` Longitudinal attachment height (C93-28)
- [ ] `weld84_angle` Transition angle α of detail 2 (C93-28)
- [ ] `weld84_radius` Finished transition radius r (C93-28)
- [ ] `weld84_reinforced_length` Length of the full-penetration reinforcement at the gusset end (C93-28)
- [ ] `weld83_thickness` Assessed plate thickness t or thinner plate t1 (C93-29)
- [ ] `weld83_thicker` Thicker plate t2 for detail 17 (C93-29)
- [ ] `weld83_offset` Residual offset e for detail 17 (C93-29)
- [ ] `weld83_slope` Taper slope as rise divided by run (C93-29)
- [ ] `weld83_weld_width` Weld face width b (C93-29)
- [ ] `weld83_reinforcement` Height of weld convexity (C93-29)
- [ ] `weld83_end_distance` Backing weld end clearance (C93-29)
- [ ] `weld83_length` Dimension ℓ at the intersecting flange (C93-29)
- [ ] `weld83_radius` Radius r at the finished intersecting flange (C93-29)
- [ ] `weld82_gap` Gap g between intermittent weld segments (C93-30)
- [ ] `weld82_web_height` Web height h in the intermittent weld detail (C93-30)
- [ ] `weld82_cope_height` Cope-hole height (C93-30)
- [ ] `weld82_attachment_length` Attachment length L for a cope hole above 60 mm (C93-30)
- [ ] `weld82_attachment_thickness` Attachment thickness for a cope hole above 60 mm (C93-30)
- [ ] `weld82_attachment_height` Attachment height for a cope hole above 60 mm (C93-30)
- [ ] `weld82_wall` Hollow-section thickness t at the seam (C93-30)
- [ ] `detail81_diameter` Reference diameter d for bolt or hole detailing (C93-31)
- [ ] `detail81_end_parallel` Edge distance e1 parallel to the load (C93-31)
- [ ] `detail81_edge_transverse` Edge distance e2 transverse to the load (C93-31)
- [ ] `detail81_inertia` Second moment of area I about the bending axis (C93-31)
- [ ] `detail81_thickness` Section thickness t at the assessed depth (C93-31)
- [ ] `thermal_duration` Heating duration (C93-34)
- [ ] `thermal_x` Observation x (C93-34)
- [ ] `thermal_y` Observation y (C93-34)
- [ ] `restrained_rate` Heating rate in K/min (C93-35)
- [ ] `restrained_spring` Axial spring stiffness of the restraint (C93-35)
- [ ] `flux_bar_net` Constant inward design net heat flux (C93-36)
- [ ] `flux_bar_section` Design section factor (C93-36)
- [ ] `flux_bar_duration` Heating duration (C93-36)
- [ ] `flux_bar_spring` Axial spring stiffness of the restraint (C93-36)

Already handled by the norm's own catalogue when entered as 0: `p_plate`, `lambda_1`, `lambda_2`, `lambda_3`, `lambda_4`, `lambda_max`, `phi_2`, `delta_sigma_p`, `delta_sigma`, `delta_tau`, `m_ed`, `f_ed`, `fz_ed`, `v_ed`, `e_fi_d`, `k_sh`, `eps_m`, `eps_f`, `p_int`, `w_line`, `hot_spot_range`, `hot_spot_frequent`, `lattice_range`, `node_equiv_range`, `node_frequent_range`, `runway_range`, `runway_frequent`, `deck_open_range`, `deck_open_frequent_direct`, `deck_cross_direct`, `deck_cross_shear`, `deck_cross_equivalence`, `deck_cross_frequent_shear`, `deck_between_utilization`, `closed_range`, `closed_frequent`, `closed_weld_moment`, `closed_weld_frequent_moment`, `hollow_range`, `hollow_frequent`, `hollow_weld_shear`, `hollow_weld_frequent_shear`, `weld85_range`, `weld85_frequent`, `weld85_root_frequent`, `weld85_shear`, `weld85_shear_frequent`, `weld84_range`, `weld84_frequent`, `weld83_range`, `weld83_frequent`, `weld83_perpendicular_range`, `weld83_perpendicular_frequent`, `weld82_ends_utilization`, `weld82_range`, `weld82_frequent`, `detail81_first_moment`, `detail81_shear_force`, `detail81_frequent_force`, `detail81_range`, `detail81_frequent`.

The label says what 0 means, need no marker: `detail81_pitch_parallel`, `detail81_pitch_transverse`.

#### EN 1994: 4 to decide

- [ ] `b_0` Mean rib width b0
- [ ] `s_s` Stiff bearing length ss
- [ ] `as_rebar` Reinforcement area As in the slab
- [ ] `fire_beam_deck_coverage` Fraction of top flange covered by profiled sheeting (C94-18)

Already handled by the norm's own catalogue when entered as 0: `p_ed`, `f_ed`, `n_intro`, `g_line`, `q_line`, `sigma_ed`, `ys`, `y_r`, `psi_vib`, `phi_t`, `eps_cs`, `fire_col_load_level`.

The label says what 0 means, need no marker: `h_p`, `fire_fill_ratio`.

#### EN 1995: 3 to decide

- [ ] `point_share` Share of the point load in the peak moment (T-30)
- [ ] `psi_2` Combination factor ψ₂
- [ ] `loss` Prestress loss ratio

The label says what 0 means, need no marker: `fall_off`.

#### EN 1997: 2 to decide

- [ ] `mobilisation` Mobilisation ratio of the passive resistance
- [ ] `nu` Poisson ratio ν

#### EN 1998: 9 to decide

- [ ] `vs_min` Lower bound of vs,30 of the assumed ground type
- [ ] `n1_60` Corrected blow count (N1)60
- [ ] `fines_percent` Fines content FC in percent
- [ ] `head_shear` Inertial head shear V
- [ ] `z_check` Depth of the checked section below the pile head
- [ ] `f_storey` Storey force Fi
- [ ] `x_pos` Position x along the span
- [ ] `xi_percent` Experimentally justified equivalent modal damping in percent (C98-09)
- [ ] `t_1` Period of this mode (C98-09)

### Order

1. **Precondition:** the running `test-small` runs of all norms have ended; no build is syncing. The shared patch rebuilds compliance and therefore every norm.
2. `git apply` the shared patch, then the norms patch, in the same pause. Seconds.
3. Each norm ticks off its inputs above and adds its markers.
4. `test-small` for compliance, then for EN 1990, 1991, 1992, 1993, 1994, 1996 and 1998, and for every other norm that added a marker.

## VDI 3805: oracle catalogue text (23 December)

Patch: `vdi3805-oracle-text.patch` (one line, fills the waiting step `text-vdi3805`; applies to live and after the two other VDI 3805 patches). The patch also says that checks against a value without a read source stay open. No new row. In the norm's `🔮️oracles/🔣️.json`, the `rationale` of the check-outcome oracle still says that it judges only kvs and its curve. Replace "judges the least kvs, the end of the kvs curve and its points" by "judges the least kvs, the authority range, the curves of valves and pumps and the extent of the referenced geometry, and leaves checks with forgotten entries open".

## Lane birth, lane wait and queue: one sequence of five patches (final, 23 December, 04:30)

Reason: on 23 December 03:14 to 03:38 every lane of EN 1996 `test-large` answered `host-free` with 42 to 53 GiB free, and a clean-up waited behind the 1700 MB of that idle run. Nothing of this goes live before the pause, TypeScript included: the TypeScript floor alone would change running tools.

Precondition: no norm run and no `repo cargo` command active. Apply from the repository root, one `git apply` per patch and in this order (one call with several patches fails on the one-line runtime schema):

| # | Patch | Files | What it does |
|---|---|---|---|
| 1 | `lane-wait-lends.patch` | 19 | A waiting run lends its memory again: the run's process-group sentinel (`sh -c read line`) is a direct child without a wait marker, so the tree never counted as waiting. |
| 2 | `one-floor-fit-down.patch` | 18 | Lane birth, see below. Needs step 1. |
| 3 | `queue-fields.patch` | 11 | Queue lines name their fields. |
| 4 | `ordering.patch` | 14 | Order of growth and marked requests; a service's growth is not a running build's. Rebased onto the `📌️top-mark` files of 23 December 03:28. |
| 5 | `red-fixes.patch` | 6 | Red host-capacity tests. Needs steps 1, 3 and 4. |

The five apply in one go on a copy of the live files of 23 December 04:25, and their `.reverse.patch` files, applied in the order 5 to 1, give those files back byte for byte. None shares a file with the patches of items 1 to 3 above. Check again before the pause (`git apply --check` for step 1; later steps only after the earlier ones): other machines write these files.

Step 2:
- A birth fits down, as `capacity.json` and its SQL oracle of 20 December demand (that test is red on live today); refused only below the working set.
- Lower bound of a birth: the larger of the root working set plus one alignment step and the recorded peak of the crate set. A new lane gets the peak from the request, because it has no record of its own. The birth line says when the lane is smaller than wanted.
- One floor, 10 % of the volume within 16 to 32 GiB, from the image shard protocol; TypeScript passes the volume size as Rust does. The reason and the 17.5 % history stand next to the value in the shard schema.
- A `host-free` refusal carries `hostFree` (free, protected, needed, wanted and fitting bytes), in the decision of TypeScript, Rust and the Python oracle. `requiredBytes` is the working set; the two expected values of 10 GiB (the wanted size) are now 8 GiB, because under fit-down 10 GiB are not needed (the reason is also in the corpus `$comment`; its rows allow no extra key).
- Every refusal reports the threshold of its own check: the decision the working set, a lane birth the working set plus 1 GiB or the recorded peak (`requiredFreeBytes` in TypeScript, `required_free_bytes` in Rust, both with the floor). TypeScript rows for 9 and 12 GiB in `birth-reclaim.test.ts`; Rust asserts the refused cases of `floor.json` (not compiled).

After step 5: native build of the `repo` binary (about 500 crates, needs its own lane and disk; time not measured), then the Rust tests of `image-shards`, the broker and `📌️top-mark`. None of the Rust in these five patches has been compiled.

The measured EN 1996 `test-large` peak (4.64 GiB) is in `floor.json`; figures: `lane-size-en1996-2026-12-23.md`. Still open in step 5: the "oversized state publication" test and the `GrantStats` validation fail.

## Closure-content age limit (decided 23 December: 3 days)

Step 6, after the five above: `git apply closure-content-age.patch` (12 files, TypeScript only, no build needed; it does not depend on them). Undo with `closure-content-age.reverse.patch`. Proof, figures and open points: `closure-content-age-2026-12-23.md`.

## ISO 16757: oracle catalogue text (23 December)

No new row for the shared fault "a missing entry counts as 0". In the norm's `🔮️oracles/🔣️.json`, the `rationale` of `iso16757-1-check-outcome` still says that the oracle judges only the script execution capacity. Replace "judges the script execution capacity in exact fractions" with "judges the script execution capacity in exact fractions and the rows that must stay open when an entry is missing or 0".

## ISO 16757: registry row for the Type 5 limit (23 December)

One new row, status unverified: at most **3** geometric elements in a Type 5 shape, ISO 16757-5:2025 §5.4, used by `iso16757.5.type5.elements.*` (`🔄️part5/🔢️type5-limit/🦀️.rs`, there only a number in the code). Once the row exists, the check has to cite it with `.ndp(…)`; it then stays open instead of passing until the number is compared with the print. No row for the 0.05 m installation clearance: the value is removed.

## ISO 16757: an infinite ratio is no longer shown as passed (23 December)

`iso16757-part-infinite-ratio.patch` (sha256 `7775cc5934e0`, 2 shared files of `structural-scene/projection-kit`: `utilisation` and its unit tests). `git apply` from the repository root, directly next to `iso16757-check-row-dash`; they share no file, so the order between them is free. It applies alone to live. Not compiled; one new unit test. Line for `build-pause.ts`:

  `patch("iso16757-part-infinite-ratio", "shared", "iso16757-part-infinite-ratio.patch"),`

## All norms: stating that a 0 was entered on purpose (accepted 23 December, 04:16; patch `stated-zeros-shared.patch`)

**Decision (coordinator):** accepted. It also replaces the `zoneZero` and `zoneZeroSource` fields of EN 1998: they leave `en1998-schema-for-build-pause.md`, and the "none" proposal of DIN V 18599 above is withdrawn. "Not decided" in the older text below no longer holds.

### What the patch is, and what leaving it out costs (VDI 3805 session)

123 files, 42 of them new: 19 shared files of the norm plugin (two of them test lists) and 104 for VDI 3805 as the first norm. Undo: `git apply -R`. How the other norms add their entries: `stated-zeros-instruction-2026-12-23.md`, one patch per norm directly after this step.

**It can be dropped.** The cost:

- Nothing breaks, nothing passes that should not, and no step that exists today needs it. Patches of other norms written with the instruction would.
- These rows stay `unverifiedBasis` for good, also in a complete document: in VDI 3805 a valve without a minimum authority, a dead band in a kvs curve, head 0 at full flow; in EN 1998 zone 0; in DIN V 18599 hot water without storage or distribution loss. To close the last two without this patch, both norms need their own fields again (`zoneZero`, `zoneZeroSource`; the nullable losses).
- Later it costs one more rebuild of all norms, because it changes the shared compliance crate. In this pause `design-cases` and `number-classes` cause that rebuild anyway, so dropping it now saves only the 0.1 s to apply and the compile errors it may bring.

**Rehearsed** with `build-pause.ts`: 122 of 122 files, `number-classes` works after it, undo leaves 0 differences. Both move the size pins of VDI 3805; with both applied, its TypeScript tests pass (268 of 268). The fallback of `number-classes` does not adjust one VDI 3805 test; that line is already in this patch.

**Checked on scratch copies:**

| Check | Result |
|---|---|
| TypeScript tests of VDI 3805 and of the shared rule | 268 of 268 |
| `wire-twins`, all norms | 12,438 of 12,438 |
| `catalogue`, `document-contract`, `operation-consistency`, `mutation-aggregate` | green |
| Rust logic (rule, checks, edits with undo, editor field), compiled with `rustc` against stand-ins for the framework | green |
| Rust against the independent Python oracle (repeated 23 December after the patch was cut again) | 1,056 rows from 79 documents: every status equal; 2 utilisations differ, both for a pump whose head at zero flow is 0, already failing (Rust 1e9, oracle 1) |

**Not proven: the real Rust build.** Open are the framework derives on the new field, the Rust SQLite code, the binary codec, the editor crates, `Cargo.lock` and golden files. Only `vdi3805 test-small` after the pause shows that; allow for a round or two of compile fixes.

**Seen in the same rehearsal, not caused by this patch:**

- `second-build` is refused: `host-capacity/🧪️tests/⚖️head-growth/🐍️.py:17` and its fixture.
- `en1998-fields` is refused: `🧪️tests/🧫️fixtures/🧭️payload-bindings/🧫️cases/🔣️.json:12`; `en1998-modal` is blocked by it.
- `din18599-existing` alone turns two shared tests red. `catalogue`: in `🔮️oracles/🔣️.json` the kind `change-construction-state` has another place in the vectors than in the kinds. `document-contract`: `must have required property 'constructionState'`; the document was not identified.
- Live, without any patch: `insert-bindings` fails, because the EN 1998 default row of `tankShellAssessments` has an empty `id`.

### The proposal as agreed

**Problem:** a check that rests on a 0 stays `unverifiedBasis`, because the document cannot say whether the 0 is meant. The row is then open for good, even in a complete document.

| Norm | Entries where 0 can be true |
|---|---|
| VDI 3805 | lower authority limit of a valve; a point with x > 0 and no flow in a kvs curve (dead band); head 0 at full flow in a Q-H curve |
| EN 1998 | acceleration 0 in zone 0 (`en1998-schema-for-build-pause.md`, rule 4) |
| DIN V 18599 | storage and distribution losses of hot water (section above) |

**Proposal: one shared statement instead of a field per norm.** Each snapshot gets an optional list `statedZeros`, empty by default:

| Field | Content |
|---|---|
| `path` | path of the entry, with id selectors, for example `site.sApR` or `curves[id=curve-kvs].points` |
| `reason` | text, for example the zone map, "no storage tank" or the data sheet |

**One rule, in the shared compliance crate, used by every norm:**

1. Entry 0, no statement: open, field named, as live now.
2. Entry 0, statement without a reason: open, the remedy names `reason`.
3. Entry 0, statement with a reason: the check counts with 0, and the row quotes the reason. In zone 0 the row becomes `notApplicable`.
4. Statement on an entry that is not 0, or on a path that does not exist: `fail`, the entries contradict each other.
5. A statement is accepted only for paths the norm lists as "0 can be true". It never helps an entry where 0 is impossible, such as a nominal diameter.
6. An edit of the entry removes its statement; renaming a row moves it, removing a row removes it. For curve points the statement covers the whole point list, because positions shift. Any edit of the points removes it.

**Work:** shared type, rule, language-neutral test vectors and Python oracle once; then per norm the schema with its twins, diff, two mutations (state, withdraw) with inverses, rule 6 in the existing mutations, text, binary and SQLite codecs, one button in the editor and one outcome document. Files not counted yet. Documents without the list should stay valid if it is optional in every codec; to be checked per norm.

**Alternative:** make each field nullable, as proposed for DIN V 18599 and EN 1992: null = not entered, 0 = meant. Simpler to read and without paths, but a schema change for every field, no reason in the document, and awkward for the x and y of curve points.

**Recommendation:** the shared list. It would replace `zoneZero` and `zoneZeroSource` of EN 1998 and the nullable losses of DIN V 18599, so both sessions should object before the decision if something is missing. EN 1992 `lapShare` is a different case (0 is common there and defined as "no lap") and can stay nullable.

**If declined:** nothing breaks, these rows stay open.

### DIN V 18599: agreed (23 December)

It covers our case completely and replaces the nullable hot-water losses. It is also better in one point: the reason stays in the document.

Entries where 0 can be true (rule 5):

| Path | Example |
|---|---|
| `dhw.storageLossKwhA` | no storage tank |
| `dhw.distributionLossKwhA` | heater at the tap |
| `dhw.specificDemandKwhPersonA`, `zones[id=…].occupants`, non-residential only | building without hot water |
| `zones[id=…].lightingPowerWM2`, non-residential only | zone without lighting |

Not allowed, because 0 is impossible: U-value, g-value, Fc and transparent share of glazing, fan power with airflow, lighting control factor.

Three conditions:

1. **Rule 6 must compare values, not commands.** `specify-dhw-system` replaces the whole hot-water system. Changing only the heater must not remove the statement about the storage loss. A statement goes only when its own entry changes. Undo restores it, as EN 1998 also asks.
2. **A statement clears only its own entry.** Q_P collects all forgotten entries. It stays `unverifiedBasis` while another one is open, and for its other reasons, such as the non-residential basis.
3. **A counted 0 never softens a failure.** If Q_P fails with the stated 0, it is `fail`.

**EN 1998: agreed, with four conditions (23 December).** The list covers zone 0 and replaces `zoneZero` and `zoneZeroSource`.

The zone itself is neither entered nor stored. It follows from one acceleration: `site.sApR` in the German annex (a_gR is derived from it and is 0 only if `sApR` is 0), `site.aGr` in the EN annex. A statement on that entry therefore also covers the derived case. The site row and the row of every building read the same statement.

1. **The allowed path depends on the annex.** Rule 5 needs "`site.sApR` with annex De, `site.aGr` with annex En". A statement on the entry that is not in use has no effect and is no contradiction. After a change of annex the other entry is open until it is stated too.
2. **Contradiction between two entries.** German annex, `sApR` = 0 with a statement, but `aGr` above 0: rule 4 does not see this, because it looks at one entry only. EN 1998 will make it a `fail` itself. Today it is a warning that `aGr` is ignored.
3. **The reason must name the source** (map or code word of the place, coordinator's decision). One text field is enough if a norm can give its own hint and remedy text per path; "zone 0" alone is not a source. The program cannot check it, so the row quotes it.
4. **Undo and duplicates.** The inverse of an edit restores the statement that rule 6 removed, together with the value. One statement per path; a second one is refused.

Not covered, and not meant to be: a very low acceleration above 0. That is a comparison with a limit, not a statement about a 0, and EN 1998 does not model it yet.

## Test arena: fixture projections admit their own arena (added by rustB, 23 December; accepted by the coordinator)

Not applied, no patch file yet: the two helpers and the reason are in `editor-arena-audit-2026-12-23.md`, last section. It changes the framework's test API (`project_and_retire_fixture_tree`, `observe_and_retire_fixture_tree`: 621 call sites by text count, definitions included, in 373 files under `🧰️framework` and `✏️s`), so it has to be written against the tree as it is at apply time.

**Order:** after items 1 to 3 and after every patch above that adds or changes tests (design cases, the schema and label items), so that their new callers are moved in the same change; before the next full norm run, which proves it. Independent of the tooling stages. Precondition: no test build running or waiting, because every listed package rebuilds its test targets.

## Job and actor test batch (added by rustB, 23 December; moved here by the coordinator)

Not run. `sh run-rustB-job.sh` (live tree, up to 247 packages, one booked call). It proves the job and actor edits of 23 December, which no build has compiled yet.

**Order:** after item 2, inside the same framework rebuild, and before the arena patch above and the next full norm run. Precondition: no other build of the live tree running. For the two open receiving laws, apply `rustB-job-probes.patch` before the batch and reverse it directly after (`git apply -R`): it prints the backtrace and the quantum state those laws need, and must not stay in the tree.

## Proc macro identity (23 December; details `proc-macro-identity-2026-12-23.md`)

In this order. Nothing is applied. Apply lines from the repository root, `T` = this ticket folder.

1. **Double build**, needs a quiet machine, changes nothing in the checkout: `repo capacity run --memory=4096 --cpu=4 -- bun "$T/proc-macro-double-build.ts"`. It builds `serde_derive` and `semio_framework_async_macros` in two roots under the system temporary folder, twice in the first one, with `-Z threads=0` and `threads=1`, and prints SVH and sha256 (also `🗑️generated/twinJ-double-build.json`). Only `--prepare` (resolve, no compile) has been run: all six resolve. It copies the registry index (51 MB) per root; a build has not been measured. Remove `$TMPDIR/semio-double-build` afterwards.
   Reading: same root differs → the compiler run itself is not reproducible (compare `threads=0` with `1`); only the second root differs → a path is in the bytes.
2. **Evict host libraries last**: `git apply -p1 "$T/unit-store-evict-host-libraries-last.patch"` (5 files under `🏗️build/🗄️cas`). **Not tested** (type check without new messages; neither the tests nor the Python model has run). `test-isolation` touches `🫂️holders/🟦️.ts` and the collector too: regenerate it afterwards.
3. **First published wins**: `git apply -p1 "$T/fleet-first-published-wins.patch"` (uploader and new `🛰️fleet/🆚️divergence/` with tests). **Not tested** (type check; one new message in `🌡️host-capacity/…/👁️observation/🟦️.ts`, a file the patch does not touch, pulled in by the new test's imports). Before an upload it asks for the key; other compiled bytes there → no upload, the cache's copy replaces the local entry, and the `remote-skip` row names crate, output and both hashes. Build script runs are not compared. The question and the upload are two requests, so two machines publishing within the same moment are still left to the server.

Reverse: `git apply -R -p1 <patch>`.

The same report proposes, separately, how editor tests can stop waiting on each other (last section): run test binaries as several processes first; no framework change, so it needs no place in this order.

## All norms: the number-class columns take only the shared words (added by the EN 1993 session, 23 December)

`ieee754-class-constraint.patch`, 50 files: 1,810 `…_ieee754_class` columns in the 15 norm databases get `CHECK(x IN ('finite','nan','positiveInfinity','negativeInfinity'))`. The three compound constraints of DIN V 18599 stay as they are.

1. **Precondition:** no norm sync and no norm build running; golden files of finished runs are carried over.
2. **Order:** after `din18599-existing-building.patch` (item 7 of the coordinator additions) and after the EN 1999 weld direction. Both change the same SQL lines and size pins, and the patch is cut on the state after both. Applied before them, it would make them fail. Independent of the schema generation: the JSON schemas do not change.
3. `git apply --check ieee754-class-constraint.patch`, then `git apply`. Seconds. `git apply -R` takes it back byte for byte.
4. **If one of the two is left out, or another norm changed its SQL first:** apply the patch with `--exclude='*<norm>*'` for that norm, then run `python3 ieee754-class-constraint.py` from the repository root (reports only) and again with `--go`. It closes the remaining columns and moves their size pins. It stops before writing if a pin was already wrong. A second run changes nothing.
5. **Then compile:** the SQL text is embedded in Rust, so all 15 norms rebuild, and the source folder of the framework module `sqlite-snapshot` changes too. Best in the same pause as the framework rebuild. Afterwards `test-small` for the norms and the companion tests of `sqlite-snapshot` (one new Rust test).

**The words have one source:** `🔢️ieee754/🧬️schema/🔣️.json` in the framework module `sqlite-snapshot`; TypeScript exports it as `IEEE754_CLASSES`. SQL cannot refer to a list elsewhere, so the words are repeated in the SQL. The new norm test `🧪️tests/🔢️number-classes` compares every column of every norm with the source, in an independent SQLite, and is entered in the package test plan. A later schema change that adds a number column without the constraint turns it red (EN 1998 step 4, EN 1994 tube shape and others: add the constraint there, or run the script).

**Size pins:** 13 contracts and their TypeScript literals, plus the second VDI 3805 fixture; ISO 16757 has only the fixture; EN 1992 and EN 1998 have none. The Rust tests read the fixtures, no Rust number changes. Examples: EN 1990 13,857 to 21,195; ISO 16757 19,555 to 22,389; EN 1993 62,312 to 102,949. Every stored database grows by that difference. The default limit is 4 MiB.

**Hub:** there is no copy of the SQL outside the 15 norm folders. Nothing to regenerate.

**Tested** on a scratch copy with both earlier patches applied: all 15 TypeScript SQLite suites green (585 tests), the framework test 6 of 6, the new test 16 of 16; before the constraint it failed for all 15 norms. Five "every choice column is closed" tests needed an adjustment, because they filled class columns with "text" or read every `CHECK … IN` as a choice (EN 1990, EN 1995, DIN EN 16798, VDI 3805, ISO 16757). **Not tested:** nothing in Rust was compiled, the package test plan was not run as a whole. The strict TypeScript check covers only the new norm test and the framework test, both without messages.

**Left open:** 35 of these columns may be NULL, because the number itself is optional (ISO 16757 all 32, DIN V 18599 two, EN 1997 one). There the database still accepts a missing word beside present bits; our readers refuse such a row. Closing that needs a rule across the three columns and is a separate change.

## Slow fleet keeps cheap units (23 December; details `offload-deadline-fallbacks-2026-12-23.md`)

`git apply -p1 "$T/offload-slow-fleet-keeps-cheap-units.patch"` (4 files under `🏗️build/🌐️remote-execution/🚀️offload`). Independent of every other step; a run sealed before keeps the old rule. **Not tested** (type check without new messages, Python model 39 of 39; the TypeScript test has not run). Reverse: `git apply -R -p1`.

Order of the `afda27605090982ad` patches among themselves: `unit-store-evict-host-libraries-last`, `fleet-first-published-wins`, `cas-test-isolation` (its tests have not run since its last change), this one; `capacity-second-build-and-lean-start` after stage 2.

## Added on 23 December, 07:15 (coordinator)

- After group B and `twins`: check the DSL schema index (EN 1996 and EN 1999 change schemas); a step for it is missing in `build-pause.ts`.
- After the final norm runs, in the live tree: `repo test-file` on the five `🥒️.feature` suites of every norm (own generated crates, own locks, so not in `norm-queue.txt`).
- EN 1995: remove the unused dev-dependency `semio-framework-test-fixtures` of the io package (changes the lock).

## DIN 4108: registry rows for limits that exist only in the program (23 December)

- Add the **215 rows** of `din4108-registry-rows-2026-12-23.json` (79 of the document checks, 136 of the design cases) to `⚖️compliance/📜️annex-and-tables/🔖️ndp/🔣️.json`, all `unverified`, then run the generator. New codes for this norm: `DIN 4108 Beiblatt 2`, `DIN 4108-4`, `DIN 4108-8`, `DIN EN 17990`; `build-pause.ts` already lists them.
- **Patch: `din4108-registry-reads.patch`** (sha256 `03aa8d789845`, 29 files, all inside `🗿️artifacts/🧱️din4108`; checks, oracle, outcome rows, one new test). The program reads and cites the rows.
- **It needs `registry-tables` and nothing else.** Without the rows the affected checks are refused and the oracle stops. No other patch in the ticket changes one of its files. Step in place of the `manual("reads-din4108", …)` line:
  `patch("reads-din4108", "DIN 4108", "din4108-registry-reads.patch", { needs: ["registry-tables"] }),`
- Applies to live of 23 December, with the R_min batch (R without the surface resistances). An older copy does not.
- Status, value and utilisation of every check stay the same; only the text and the cited ids change.
- Afterwards run `din4108 test-small`: the patch has never been compiled.

## VDI 3805: registry rows for limits that exist only in the program (23 December)

- Add the 22 rows of `vdi3805-registry-rows-2026-12-23.json` to `⚖️compliance/📜️annex-and-tables/🔖️ndp/🔣️.json`, all `unverified`, then run the generator. They are the first rows of this norm: smallest kvs for 15 nominal diameters, the 5 % band around kvs, three temperature limits, two limits of the heat exponent, the tolerance of a connection direction.
- Whether the sheets give these values at all is not known. The clause is therefore `not known`.
- The program reads and cites them with `vdi3805-reads.patch` (sha256 `b74bed8e34ca`, 12 files, all inside `🗿️artifacts/🏭️vdi3805`): program, both Python oracles, text of the outcome feature, three new tests. Status and utilisation of every row stay the same; only the text and the cited ids change.
- **It needs `registry-tables` and `stated-zeros`, in this order.** It does not apply without `stated-zeros-shared.patch`, because both change the same places. The step therefore moves from its `manual` line to directly after `patch("stated-zeros", …)`:
  `patch("reads-vdi3805", "VDI 3805", "vdi3805-reads.patch", { needs: ["registry-tables", "stated-zeros"] }),`
- Without the rows the affected checks are refused and the two oracle self-checks fail. If `stated-zeros` is left out of the pause, leave this step out too and tell the VDI 3805 session; it then needs a second cut.
- After the pause `vdi3805 test-small` must prove both patches. Neither has been compiled with cargo.
- Not in the file, because a row holds one number: the series of nominal diameters, the pressure classes, the code lists (connection type, medium, charset, fuel, filter class), the mandatory records with their field counts, and formats.
- `stated-zeros-shared.patch` was cut again on 23 December after the last change of the checks (sha256 `8f85fe553bec`, 123 files); it applies to live. An older copy does not.

## EN 1992: registry rows for limits that exist only in the program (23 December)

- Add the 43 rows of `en1992-registry-rows-2026-12-23.json` (written by `en1992-registry-rows.py`) to `⚖️compliance/📜️annex-and-tables/🔖️ndp/🔣️.json`, all `unverified`, then run the generator.
- Statuses do not change: the checks already stay open through `unsourced` in the norm. The patch below then makes the checks read the numbers.
- Clauses and values are recollection. Four rows note a German value that may differ.
- **Patch: `en1992-reads.patch`** (26 files, all under `🏛️en1992`; program, oracles, tests, README). Needs `registry-tables`: the row ids are unknown before, and `ndp()` refuses unknown ids. Step in `build-pause.ts` in place of the `manual("reads-en1992", …)` line: `patch("reads-en1992", "EN 1992", "en1992-reads.patch", { needs: ["registry-tables"] }),`
- Applies to live of 23 December, 10:20. `design-case-open-refusal-norms.patch` applies before and after it. It touches no fixture and no outcome row.
- To know before applying: information values of ten design-case entries change from `info` to `unverifiedBasis`; verdicts on limits do not change (report, "Registry reads").
- Afterwards: compile EN 1992 and run its small tests; the patch has never been compiled.

## EN 1991: registry rows for numbers that exist only in the program (23 December)

- Add the 20 rows of `en1991-registry-rows-2026-12-23.json` to `⚖️compliance/📜️annex-and-tables/🔖️ndp/🔣️.json`, all `unverified`, then run the generator.
- No document check changes its status, value or utilisation. Six design-case results change from `info` to open, because they now cite unverified rows: E13.10 `factor`; E16.01 `v_b`, `q_b`; E16.03 `c_prob`, `v_b`, `q_b`.
- The program reads the rows through the patch in the next section.
- Clauses and values are recollection, nobody read them in print. `naDe` is empty because the German values are unknown.

## EN 1991: registry reads and enclosing area (two patches, 23 December)

Nothing of either patch is live or compiled. Both apply from the repository root with `git apply`.

| Step | File | Needs | Place |
|---|---|---|---|
| `reads-en1991` | `en1991-registry-reads.patch` (17 files) | `registry-tables`, `design-cases-norms` | after `design-cases-norms`; replaces the manual step |
| `area-en1991` | `en1991-enclosing-area.patch` (1074 files, mostly example documents) | `reads-en1991`, `en1998-fields` | directly after `reads-en1991`, before `number-classes`, `schema-generate` and `twins` |

```ts
patch("reads-en1991", "EN 1991", "en1991-registry-reads.patch", { needs: ["registry-tables", "design-cases-norms"] }),
patch("area-en1991", "EN 1991", "en1991-enclosing-area.patch", { needs: ["reads-en1991", "en1998-fields"] }),
```

- `reads-en1991` must come after `design-cases-norms`: both change the refusal line in the EN 1991 catalogue. The patch is cut on the changed line and keeps the citation in it. It does not apply to live without that step.
- `number-classes` refuses the EN 1991 files of its own patch after `area-en1991`; its script covers them (tried on a copy: 201 columns, 2 size pins, SQLite TypeScript 53 of 53 afterwards).
- The mutation count of EN 1991 in the payload bindings goes from 324 to 325.
- After `area-en1991` the three `.pack.semio` example files are out of date until the golden run of EN 1991 writes them. Until then the tests that compare pack and text fail.
- Tried in this order on a copy, all applied: `din18599-existing`, `din18599-shared`, `en1999-weld`, `en1998-fields`, `design-cases`, `design-cases-norms`, `reads-en1991`, `area-en1991`, `stated-zeros`, `stated-zeros-din18599`, `en1996-bounds-labels`. `stated-zeros-en1998` was not tried after its own predecessors.

## EN 1990: registry rows for values that exist only in the program (23 December)

- Add the 53 rows of `en1990-registry-rows-2026-12-23.json` (written by `en1990-registry-rows.py`) to `⚖️compliance/📜️annex-and-tables/🔖️ndp/🔣️.json`, all `unverified`, then run the generator: Table 2.1, 100 years of a bridge (A2.1(1)), Tables B4 and B5, RC of a CC, Table D1, Table D2, and the C.7 factors 1.0 and 0.4 outside the range.
- Values and clauses are recollection; the German values are copied from the EN values and may differ.
- Statuses of met checks do not change: they already stay open through `coded_value_note`. Afterwards the EN 1990 session reads the numbers with `ndp(...)` and removes that note. A warning that then cites such a row becomes `unverifiedBasis` (working life, DSL, IL, RC against CC); the outcome rows have to follow.

## Already applied: two test patches (23 December, 07:47; do not apply again)

`incremental-audit-once.patch` and `history-sweep-shards.patch` are in the live and the frozen tree; neither is a step of the pause. Test code only. Undo in live with `git apply -R`, in the frozen tree with `python3 -I norm-frozen-apply-twinJ.py --restore`. A copy of the live tree taken before 07:47:51 on 23 December does not hold them.
Proof: `en1996 test-large` 200 passed, 0 failed, 1 ignored; shard union and kind order 2 of 2 (`norm-frozen-law-tests.sh`). Open: the compliance unit tests (202 units to compile by unit graph), to run with the shared batch after group B; EN 1995's large run on the new law.

## After group B: compliance unit tests with the shared batch (coordinator, 23 December)

Add `-p semio-s-plugin-norm-compliance` to the package list of 18 in `run-rustB-frozen-shared.sh` (same frozen tree, store, `semio-framework-value/testkit`, `--all-targets`). This runs the new read-audit unit test of `incremental-audit-once.patch`, which no norm crate holds. Alone it would compile 202 units anew (unit graph, 23 December). New test to look for: `read_audit_builds_each_changed_document_once_for_all_units`.

## EN 1994: registry rows for limits that exist only in the program (23 December)

- `python3 en1994-registry-rows.py` reports only (dry run: 20 rows added, 0 existing entries changed); then `--write`, then the registry generator, together with the other collected rows.
- All 20 are `unverified`; values are those of the code, clauses are recollection, nobody read them in print. `naDe` is the value the program uses in the German annex, not a German value that was looked up.
- Statuses do not change: the checks stay open through their partial factors. Afterwards the EN 1994 session cites the rows (`BASIS` in `🧮️compliance/🦀️.rs`, `constant_basis` for C94-02).
- After `publication-collector-memory.patch` is installed (group A), `install-a.sh` sets the time in this file back to 0, so the collection starts again; nothing has to be deleted: `.🧬semio/🦑️repo/⚡️cache/implementation/contents/collected.json`. Since 23 December 09:4x it holds a date in 2100, which pauses the collection of unnamed contents (coordinator).

## EN 1993: registry rows for numbers that exist only in the program (23 December)

- Add the 364 rows of `en1993-registry-rows-2026-12-23.json` (written by `en1993-registry-rows.py`) to `⚖️compliance/📜️annex-and-tables/🔖️ndp/🔣️.json`, all `unverified`, then run the generator.
- Step for `build-pause.ts`, in place of the `manual("rows-en1993", …)` line: `rowFile("rows-en1993", "EN 1993", "en1993-registry-rows-2026-12-23.json"),`
- Tried on a copy: `enterRows` adds 364, a second run adds 0; the generator's `--check` is ok. The EN 1993 table grows from 114,915 to 156,513 bytes; the generator refuses more than 200,000.
- Contents: 186 rows of EN 1993-1-9 (detail categories and their limits for the design cases), 65 of 1-1 (Tables 5.2, 6.1, 6.9, Eq. 6.67, Annexes A and B), 52 of 1-8, 28 of 1-2, 27 of 1-5, 6 of the other parts. The script checks that each number stands in the Rust file named for it.
- Clauses are recollection, nobody read them in print. `naDe` is the value the program uses for both annexes, not a German value that was looked up; it may differ, above all for 350 °C (class 4 in fire) and γ_M0, γ_M1 of stainless steel.
- Statuses do not change: the checks already stay open through `unregistered`. Afterwards the EN 1993 session reads the numbers with `ndp(...)` and removes that call where every number has a row.
- No row, because the program holds no number of its own there: the plate factor k of `1-7.lateral`, and the design cases that only combine entered values (C93-01, 02, 04 to 07, 09, 10, 12, 14). They stay open. The nomogram of `1-1.6.3.1.3.lcr` is not part of EN 1993-1-1 and stays open too.
- Already in the registry, so not in the file: γ_R = 1.5 (`v-860.1`, for `1-11.tc`) and 0.8 and 1.4 of EN 1993-1-5 7.2 (`v-371.1`, for `1-5.7.2`).

## Registry steps in build-pause.ts (23 December, 09:50; this replaces the "no step yet" remarks above)

- One step per norm (`rows-en1990` to `rows-iso16757`), then `ndp-tables` (codes `DIN 4108 Beiblatt 2`, `DIN 4108-4`; new table crates for VDI 3805 and ISO 16757: manifests, `📋️build-owners.json`, locks), then `registry-tables`. Row ids: `registry-row-ids-2026-12-23.md` (890 new). Rows in a row file are refused unless `unverified`; the 36 EN 338 rows of the EN 1995 script are `verified`. The EN 1998 script also removes `ndp.en1998.en.torsion.simplified-bound`.
- ISO 16757: `iso16757-registry-rows-2026-12-23.json` (1 row, `type5.elements`), written here from the code.
- Not compiled: whether the workspace builds with the two new table crates shows first in the pause.
- `din18599-document-contract-shared.patch`: applied in live (coordinator), no step.
- `schema-generate` runs once before `twins`. `design-cases` cuts both patches itself.

## EN 1990: the checks read and cite the 53 rows (23 December; step `reads-en1990`)

- Patch: `en1990-reads.patch`, 18 files, all inside `🗿️artifacts/⚖️en1990`. Needs `rows-en1990` and `registry-tables`; without the rows every affected check is refused. Line for `build-pause.ts`, in place of the `manual("reads-en1990", …)` line: `patch("reads-en1990", "EN 1990", "en1990-reads.patch", { needs: ["registry-tables"] }),`
- If EN 1990 changes before the pause and the patch no longer applies, cut it again from the repository root: `python3 -I -B <ticket>/en1990-reads-patch.py <ticket>/en1990-reads.patch`. The script changes nothing in the tree and stops when a place is missing.
- **Order with `design-cases` (rehearsed 23 December, 10:30):** `build-pause.ts --from=rows-en1990 --to=outer-locks` on a copy, all present file steps applied, none refused, undo restored every file. `reads-en1990` 18 of 18 files, `design-cases` 8 of 8, `design-cases-norms` 15 of 15. The merged EN 1990 files parse and keep both changes; 243 outcome rows agree. Not compiled.
- **Repaired on the way:** `design-case-open-refusal-patch.py` no longer changes two lines of the EN 1994 catalogue test. EN 1994 rewrote them at 10:16 and they accept the open status now. Before the repair `design-cases` was refused. Any later edit of a test line named in the script stops the cut again, so rehearse right before the pause.
- **For the owner of `build-pause.ts`:** `designCaseInputs` returns an empty list when the cut from live fails. The rehearsal then reports a missing file instead of the real message (norm and text that no longer fit).
- Program: Table 2.1, A2.1(1), B4, B5, B.3, D1, D2 and the C.7 factors outside the range come from `ndp(...)`; each check cites only the rows it uses. `coded_value_note` is gone. The signatures of `k_n`, `k_d_n`, `test_design_value` and `standard_evaluation` take the annex.
- **Status change (decided by the coordinator: A).** A warning that cites an unverified row becomes `unverifiedBasis` through the shared `judge_basis`. Rows: `table-2.1.design-working-life` (fail-26), `a2.working-life` (pass-v30-6), `annex-b.dsl` (fail-23), `annex-b.il` (fail-24), `annex-b.rc-vs-cc` (pass-v30-7), and `dsl` and `il` of the catalogue entry E90.05. The text of the five report rows says in both languages that the recommended value is not met, with declared value, recommended value and remedy; utilisation and remedy stay.
- New tests: `every_row_of_the_coded_tables_is_cited_by_its_check` (all 53 rows), `the_catalogue_cites_the_rows_of_the_coded_tables`, `no_check_holds_a_number_of_the_coded_tables` (18 functions), `an_unmet_recommendation_on_an_unverified_row_says_so` (the five rows). The oracle keeps its own tables and compares them with the 53 rows in its self-check.
- Checked on a copy with the 53 rows: registry `--check` ok, 242 outcome rows agree, 356 fixture documents give the same rows and utilisations as before. Rust neither compiled nor run.

## EN 1994: the checks read and cite the 20 rows (23 December; step `reads-en1994`)

- Patch: `reads-en1994.patch`, 15 files changed and 3 new, all inside `🗿️artifacts/🧩️en1994`. Needs `rows-en1994` and `registry-tables`; the line in `build-pause.ts` is right.
- The rows hold several of their values as readable text (`name value …; name value …`). Rehearse with the current `en1994-registry-rows.py`; ids and number of rows are unchanged.
- If EN 1994 changes before the pause and the patch no longer applies, cut it again from the live tree: `python3 -I -B <ticket>/en1994-registry-reads.py <empty scratch folder>`. The script changes nothing in the tree and stops when a place is missing.
- New test `registry_reads`: no number of the rows stands as a literal in the functions that use it, and each check cites its row. Values, statuses and utilisations stay the same. Evidence and run ids: `norm-en1994-2026-12-22.md`, section "Test run 10".
- Shared, separate: `diagrams-gallery-retire.patch` (one file, `📇️registry/…/📈️diagrams2d/🪟️window/🦀️.rs`), see "Shared faults" there. Neither patch has been compiled.

## EN 1993: checks read and cite the registry rows (added by the EN 1993 session, 23 December)

1. **Precondition:** `registry-tables` has written the 364 EN 1993 rows. Not before: the program finds no value for an unknown registry id.
2. Apply `en1993-registry-reads.patch` (54 files, EN 1993 only: program, README, scene diagrams, outcome oracle, one new test with its table, one new outcome document). It changes two results: the stainless member check under the EN annex and the slip check of joints with tension (numbers in `norm-en1993-2026-12-22.md`). Step line for `build-pause.ts`, in place of the `manual` line:
   `patch("reads-en1993", "EN 1993", "en1993-registry-reads.patch", { needs: ["registry-tables"] }),`
3. Keep it before `design-case-open-refusal-norms.patch` and `ieee754-class-constraint.patch`; both still apply to EN 1993 after it.
4. Then compile and run `test-small` for EN 1993. The patch is not compiled. The golden scene is expected to change again (citations and some explanation texts).
5. If EN 1993 changes in live after 23 December 10:46, `git apply --check` first. The EN 1993 session cuts the patch again if it no longer fits.

## DIN EN 16798: the checks read and cite their registry rows (23 December; steps `rows-din16798-remaining`, `reads-din16798`)

- **New row line** after `rows-din16798-decision1`: 145 rows of the remaining tables, same JSON, key `remaining`.
  `rowFile("rows-din16798-remaining", "DIN EN 16798", "din16798-registry-rows-2026-12-22.json", "remaining"),`
  With `buildPause` (17) and `decision1` (11) that makes 173 rows. No row is verified: the 78 read in an excerpt lost that status, because a reseller republished it. The JSON was rewritten on 23 December: `buildPause` rows now carry their German values, and three `decision1` ids are now `outdoor-air.dwelling.category-ii.person-with-area`, `.area` and `.person-only`.
- **Patch: `din16798-registry-reads.patch`** (sha256 `3d93f2a3ff6b4221dc78381643481016de4cfb520b36d19dc9dff919a1a37e0e`, cut again on 23 December after the PMV changes in live and the new row statuses, 25 files, all inside `🗿️artifacts/🌬️din16798`: program, one scene diagram, names oracle, two case files, outcome feature, tests).
- **It needs all three row steps, `registry-tables` and `din16798-local-air`.** Without the rows the affected checks are refused; without the local-air step the patch does not apply. Line in place of the `manual("reads-din16798", …)` line, but placed **after** `din16798-local-air`:
  `patch("reads-din16798", "DIN EN 16798", "din16798-registry-reads.patch", { needs: ["registry-tables", "din16798-local-air"] }),`
- **What changes:** the table values come from the registry and each compared row cites the ids it rests on. The values are the same numbers. Statuses do change, by the rule for open rows: a met limit on an unverified row becomes `unverifiedBasis`. All 173 rows are unverified, so no DIN EN 16798 row passes on them; the example test accepts that. A missed limit still fails. The module `open_limits` is gone; its tests stay.
- **Checked** on a fresh copy of live with the local-air step applied: `git apply --check` and apply without a refusal. On the work copy: names oracle ok (89 table values equal to the registry, 5 comfort cases, 34 missing-input cases), hygienic fixture 7 of 7, changed Rust files parse. **Not compiled, no Rust test run.** The outcome feature has no adapter yet, so its changed rows have not been executed.
- If DIN EN 16798 changes in live before the pause, `git apply --check` after the local-air step first; the DIN EN 16798 session cuts the patch again if it no longer fits.

- **Script `din16798-local-air-temperature.py` changed on 23 December at 11:28** (SQLite admission: 20 tables, one more counted field). Same 295 files, same step line.
- **Not in this pause:** `din16798-mechanical-cooling.py` (286 files). It comes with the schema bounds after the first complete DIN EN 16798 test run, and needs `din16798-local-air` and `reads-din16798`. Directly after it: the shared `setfield-typed-choices.patch`, which converts and shows the SFP class and contains `properties-number-picker.patch`, then `din16798-pickers.patch` (3 files). `field-meta-choices-optional-choice.patch` is replaced by `field-meta-choices-every-form.patch` and must not be applied.

### EN 1994: registry row for the damage equivalence factors

New row `ndp.en1994.2.fatigue.damage-equivalence`, status `unverified`, source not yet found (values from memory). It holds λ₁ in the span and at supports, λ_max, λ_v,1, the reference lorries and the exponents, which `fatigue-load-model-en1994.patch` keeps as named constants in `🚚️fatigue-vehicle/🦀️.rs`. EN 1994 delivers the row and the reads together with the next cut of `reads-en1994.patch`, after the load model is in live.

### EN 1994: state for the final rehearsal (23 December; replaces the counts in the EN 1994 entries above)

- `fatigue-load-model-en1994.patch` is applied in live; it is no step of the pause.
- `rows-en1994` now adds **21** rows: `ndp.en1994.2.fatigue.damage-equivalence` is written, `unverified`, source not yet found. The text "20 registry rows" of the step in `build-pause.ts` is only a label; the id list `registry-row-ids-2026-12-23.md` misses this one id.
- `reads-en1994.patch` re-cut from live: 20 files changed, 3 new. It also covers load model 3 and the new oracle parts.
- `design-cases` must be cut again from live right before the pause, as described there.

### EN 1994: stand-ins for missing entries (not in this pause)

- Patch `stand-ins-en1994.patch`, 13 files, all inside `🗿️artifacts/🧩️en1994`, SHA-256 `2fe256526054703a2a647537f7759f2146f6d0fd1d8965274fc14d6dd8343989`. Apply with `git apply` from the repository root **after the first small run of EN 1994 and before the golden run**; it needs `reads-en1994`. No registry, schema, twin or lock change.
- It changes texts of most stored reports and the scene, so a golden run before it would have to be repeated. Not compiled. Details: `norm-en1994-2026-12-22.md`, section "Stand-ins for missing entries".

### EN 1994: complete examples (not in this pause)

- Patch `complete-examples-en1994.patch`, 63 files, all inside `🗿️artifacts/🧩️en1994`, SHA-256 `77e4923c5c0e53f8e9e6f46d6e8f9febabe92817f48be2be95cd47ddbd10cd34`. Apply with `git apply` from the repository root **directly after `stand-ins-en1994.patch` and before the golden run**. No registry, schema, twin or lock change.
- The golden run must rewrite the packs from the DSL text; until then the pack tests of floor beam and bridge girder fail. Not compiled. Details: `norm-en1994-2026-12-22.md`, section "Complete examples".
- **EN 1994 golden run, complete list of files to write and copy back (replaces earlier lists):** three scene goldens in `🎬️scene/🧪️tests/🧫️fixtures` (`🏛️scene`, `🌉️bridge`, `🎪️showcase`; the last two are empty, 0 bytes, since 20 December), the two packs in `🖼️assets` (floor beam, bridge girder) and `composite-bridge-girder.spr.semio`.
- **New order (coordinator, 23 December):** both EN 1994 patches go into live with the second batch, before the first small run of EN 1994: first `stand-ins-en1994.patch`, then `complete-examples-en1994.patch`. This replaces "after the first small run" above.

### Shared: goldens are written only on request (23 December, written by the EN 1994 session)

- Patch `golden-writes-only-on-request.patch`, 3 files, SHA-256 `064fb360ffe330714068f112baccff2247b0e40c7c2f8919be0ced66585958c4`: the shared helper `assert_golden` with its test (`🎬️structural-scene/🧰️projection-kit`) and the digest test of EN 1998. Apply with `git apply` from the repository root, after the first EN 1994 run and before the golden run.
- Before: `assert_golden` wrote a missing or empty golden without `SEMIO_UPDATE_GOLDEN`, failed once and passed in the next run. The EN 1998 digest test wrote a missing file and passed at once. Now both only read; a missing or empty golden fails and names the file.
- `assert_golden` is used by EN 1990, 1991, 1993, 1994, 1995, 1997, 1998, DIN EN 16798 and VDI 3805. All other golden, pack and asset tests of the norm plugin already wrote only with the switch.
- The helper and its new test compiled alone and passed (`20261223T140710280Z-12785-jrnz3u`). Not compiled inside the crates.

- **EN 1994, 23 December, after small run 3:** `diagrams-gallery-retry.patch` (SHA-256 `bec70f68b699fe4584272cc9a62c5f3aa9cdbb738a4df7c93e515d6a97e30cc4`, shared diagrams window and its test; applies to live and frozen). Needed for the EN 1994 studs window.
