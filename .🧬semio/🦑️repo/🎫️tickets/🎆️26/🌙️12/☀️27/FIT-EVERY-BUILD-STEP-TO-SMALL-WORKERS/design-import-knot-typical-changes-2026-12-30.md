# 🪢 Would cut imports make our real type checks small?

One page for the decision, 30 December 2026, second version (14:20). Counted on live, read-only, no code written.
The first version said "no". It asked only whether a change falls below the present small booking. With further steps in the booking the answer changes.

## Third version, 14:35: this comes before everything below

**The ordinary command loads far more than this page counted.** `repo stage typecheck` and the land gate check the changed scripts AND the files that import them, nearest first, at most 400. The tables below count the changed scripts only. They hold for `--no-importers` and for our check by hand, not for the ordinary command.

| Of 207 landings, changed scripts with their importers | at most 520 source files | 1,250 | 2,500 | at the limit of 400 importers |
|---|---|---|---|---|
| today | 25 | 30 | 30 | 147 |
| after 4 doors | 27 | 33 | 33 | 112 |
| after 14 doors | 28 | 38 | 42 | 101 |

- **For the ordinary command the doors bring next to nothing: the answer is no.** Nearly every change has some importer in the circle.
- So "4 doors: 122 landings" below is true only for a check of the changed scripts alone.
- **What follows:** check in two halves. The changed scripts first (small, on any machine, seconds), then the importers together on the one large machine, as "types owed". That is what we do by hand today; the command would have to offer it and say plainly that the second half is open.
- Counted with `import-knot-with-importers.py`.

## Answer for the changed scripts alone

- **Below the small booking: no.** Of 203 landings since 23 December with scripts of the build library, the process module or the shared worktree, 66 are small today, 90 after fourteen cuts.
- **Cheaper than 3,192 MB: yes.** Today 91 of 203 load at most 1,250 source files. Three doors make it 116. Fourteen doors bring 189 to at most 2,500.
- **Three doors are cheap (43 importing files). The other eleven cost about 540 more importing files** and pay only if a check of 2,500 files really needs much less than 3,192 MB. That is not measured.

**A door hides the knot from the type checker. It does not untie it.** When the library runs, the same files load each other as before, and nobody has less to understand. Only the check of a change becomes smaller.

## The doors, best first

A door is a small file with types only. The importers use it; the real file is loaded behind it by a path the compiler does not follow. The real file is checked against the door, otherwise an error could hide there. Nothing moves; one file is new and the importers change one line or a few.

| | Door in front of | Importers (tests) | Of these files in the sync digest | Landings at most 1,250 | at most 2,500 | MB per landing |
|---|---|---|---|---|---|---|
| | today | | | 91 | 91 | 2,040 |
| 1 | `🔬️typecheck` | 26 (11) | 7 | 106 | 106 | 1,855 |
| 2 | `🚒️edit-health` | 10 (4) | 6 | 113 | 113 | 1,765 |
| 3 | `🌡️host-capacity` | 98 (63) | 19 | 116 | 117 | 1,727 |
| 4 | `🌐️remote-execution/🚢️status` | 7 (3) | 3 | 122 | 123 | 1,658 |
| 5 | `🛠️dev/📸️cut` | 53 (15) | 13 | 125 | 128 | 1,613 |
| 6 | `🌱️birth/🎟️authority.ts` | 7 (1) | 6 | 127 | 134 | 1,564 |
| 7 | `🛰️sidecar/🚦️ready` | 109 (97) | 8 | 128 | 150 | 1,451 |
| 8 | `🧭️invocation/🛰️plan` | 38 (23) | 7 | 133 | 160 | 1,364 |
| 9 | `📥️caller/📤️child` | 45 (23) | 4 | 134 | 167 | 1,312 |
| 10 | `🛰️sidecar/👷️agent` | 9 (8) | 2 | 134 | 173 | 1,271 |
| 11 | `🔬️checkout-test/👷️worker` | 19 (9) | 9 | 137 | 176 | 1,236 |
| 12 | `💾️storage` (TypeScript package) | 52 (14) | 11 | 137 | 186 | 1,167 |
| 13 | `🌐️remote-execution/🛰️sidecar` | 25 (21) | 5 | 141 | 189 | 1,132 |
| 14 | `🏗️native-build/🎟️admission` | 82 (64) | 12 | 142 | 189 | 1,104 |

- Doors 1, 2 and 4 without 3 give 116 landings at most 1,250.
- **MB per landing is an estimate.** Steps assumed: 512 MB up to 520 source files, 700 up to 760, 1,050 up to 1,250, 1,800 up to 2,500, else 3,192. Only the points up to 761 loaded files are measured. About 268 files of the compiler come on top of the source files.
- Contract files: none. Native input: one, at door 9. **Every door touches the sync digest**, its own file included; measured harmless so far for native sync services, but main decides each time.
- `🚒️edit-health` lies in the shared worktree and is held: only with a yes from the user.
- A test needs the real file. Counted so that all tests keep importing it: 120 in place of 122 after four doors, 186 in place of 189 after fourteen. It hardly matters.

## Recommendation

1. **First the steps in the booking**, without any cut: up to 1,250 files. 25 landings profit at once.
2. **Then doors 1 and 4** (`🔬️typecheck`, `🚢️status`), each a stage of its own. Door 2 if the user agrees.
3. **Before anything beyond that, one measurement:** a check of about 2,500 files. If it needs less than about 1,800 MB, doors 5 to 14 are worth a plan. If it needs nearly 3,192, stop after step 2.
   Today no real change has that size (they load fewer than 1,000 files or about 3,800), so the set must be put together for the purpose.
4. The rest stays with one large machine and "types owed".

## Decided by the main session, 14:20 (before the third version; to be decided again)

1. Booking steps up to 1,250 files, measured with the configurations the command really uses.
2. Doors for `🔬️typecheck` and `🚢️status`, one stage each. The importers change only their import line. A test turns red when the real file and its door differ. A list shows what these files do when they are loaded, so that no effect at load disappears. Before landing: how often the touched files changed since the seven sync services started.
3. One measurement at 2,500 files on g1-m16. It decides about the other eleven.

`🚒️edit-health` stays held.

## Limits

- Searched greedily, the best next door each time; a better order may exist.
- Landings are read from their rollback folders. Files that no longer exist are left out, and so are the files that import a changed file.
- The small booking works only where all checked files belong to the project `library`. Files elsewhere in the framework are checked with the root configuration and still book 3,192 MB; the repair is under way.

Scripts here: `import-knot-doors-by-booking.py`, `import-knot-doors-tests-stay.py`, `door-importers.py`, `import-knot-typical.py`, `small-range.py`.
