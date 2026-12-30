# 🖥️ Shared display faults of the static norms site

## Fixed

| Fault | Cause | Patch (this folder) | Rebuild |
| --- | --- | --- | --- |
| Properties rows drawn over each other; docks cover first and last rows | norm windows treated as edgeless canvases, columns shrunk to the window | `site-display-faults-frozen.patch` | shell |
| Diagram windows clip the drawing (trees take equal shares) | tree `flex-1` inside a flowing column | `site-display-faults-trees.patch` | shell |
| Tree window empty after a split (regression of the dock fix) | bottom inset measured from a stale dock position | `site-display-faults-dock.patch` | shell |
| Diagram canvas grows without end (regression of the scroll fix) | canvas height taken from the column it grows | `site-display-faults-surface.patch` | shell |
| Settings search shows `[object Object]` | label object passed as placeholder | `site-display-faults-frozen.patch` | shell |
| 2D diagrams dark on dark | literal light-theme greys in the lowering | `site-display-faults-ink.patch` | cores |
| "1 Zones", "1 document-level checks" | missing singular | `site-display-faults-plural.patch` | cores |
| 3D building cut off | first camera ignores the window shape | `site-display-faults-fit.patch` | cores |
| Floor area in mm², loads in MPa | unit preset overrode the field's unit | `site-display-faults-units.patch` | cores |
| Repeated legend entries, overlapping title and marker label | one legend entry per series, fixed label positions | `site-display-faults-legend.patch` | cores |
| Diagram description repeats every series name | names listed per series object | `site-display-faults-series.patch` | next version (live only, too late for the cores) |
| "Overview" covers "Panel" and "Fullscreen" | floating button without reserved room | `site-display-faults-overview.patch` | shell |

All patches are applied to the live tree. Shell checks: vitest, 3 files, 11 tests passed, run with plain node and a scratch config because the repo's config refuses without `repo`. The Rust patches and their tests were not compiled or run here.

## Next version (DIN 18599, ordered by how much a visitor is disturbed)

The cores contain the patches up to `legend.patch`; `series.patch` is in the live tree only and ships with the next version, as do the entries below marked "core".

1. Diagram description and screen reader text repeat every series name (core; `series.patch` already applied live).
2. 390x844: 2D drawings keep their 640 px scene and are cut off left and right (canvas needs a fit of its first camera, like the 3D view; shell and producer).
3. Outliner: the zone subtree and a search field are emitted as a row value and render in the value column (core).
4. Properties: long evidence drafts with walls of help text dominate the window; the text boxes show only nine lines (core).
5. Narrow columns cut labels and values ("Net floor ar...", "Use cl...", "Detailed m").
6. First load shows two empty grey panes for about half a minute without any progress (seen on this busy machine, not measured elsewhere).
7. Checks: an unlabelled accent-coloured progress bar reads as a glitch; the counts are symbol strings without a legend.
8. Model at 390x844: the Projection control is covered by the window menu button.
9. Overview page: one small tile in an empty page.

## Second shell patch (`site-display-faults-shell2.patch`, live tree patched, frozen dry-run clean)

- Numbers: shown in the UI language (DE comma, EN point), no trailing zeros, never grouped. Typed: point and comma both separate decimals, except the active language's grouping shape (DE `1.000` = 1000, EN `1,000` = 1000); both separators outside that shape are refused. Test `framework/ui/contract/tests/number-notation`. Not covered: slider readouts, command forms, window measures, table cells.
- Outliner: a row holding a section of its own showed it in the narrow control column (group name left, list right; at 390 px the RC member list had width 0). The section now sits below the row. Test `Interpreter/tests/section-inside-a-row` (fails without the fix).
- Norm switching: the previous norm stayed mounted by design (desktop budget 4, about 1 GB each). Budget is now 1 pristine norm; edited norms are kept. Test in `semio-tech/norms/tests`.
- Tests ran with plain vitest (not repo). One staged-arg-controls case (`stepper.shown` label) fails with and without these changes. The playwright geometry suite did not run (browser not installed).

## Dead core instance (patch `site-display-faults-lost[-frozen].patch`)

A guest that refuses a whole turn (`ui.fixed-capacity`) leaves its actor terminal; every later refresh throws `actor-poll.terminal` and the error only reached the console. Windows now show the fault with a Reload button and the stale content is inert. Test: `ShellHost/🩺️fault/🧪️tests/🪦️lost-instance` (6 cases, plain vitest, not `repo`). Applied to `~/norms-web` by the site agent, not in the build on port 8794, not browser-checked.

## Sweep on port 8794 (core build of 24 Dec, one entity per kind via outliner Select)

- Core refuses the turn and the app is dead: EN 1993 fire-1; EN 1997 slope-S1, upl-U1 (each as first selection), wall-W1 (third); EN 1999 fire-1 (after four selections).
- Properties "could not be drawn": DIN 18599 zone-living (129 nodes, 2270 items, 4919534 bytes); EN 1993 member-b1 (129, 2057, 4532966).
- No fault: DIN 4108, DIN 16798, EN 1990, 1991, 1992, 1994, 1995, 1996, 1998, ISO 16757, VDI 3805. Other EN 1993 kinds draw (load case shows no section). EN 1997 layer water regime not confirmed.
- Selecting shows no Properties section (cause not established): EN 1990 actions and action effect; EN 1993 member action, load case; EN 1994 shear studs; EN 1996 chase; EN 1999 section, alloy, fire insulation.
- Blank Properties rows without any message, guest side: request `norm.en1993.play.properties / norm-inputs-root offset 0 rows 35`, answer total 38 length 2; after scrolling the new range is sent and answered with no rows. Drawn/total in "Document": DIN 4108 7/11, DIN 16798 11/13, DIN 18599 12/22, EN 1990 12/26, EN 1992 6/13, EN 1993 2/38, EN 1994 7/13, EN 1995 3/16, EN 1996 5/10, EN 1997 7/22, EN 1998 1/24, EN 1999 2/19.
- Values: EN 1994 span 8000 to 11000 is correct (shear connection 151 % Fail, bending 36 %, deflection 80 %, shear 13 %). EN 1993 act-b1-g M_y,k edit not verified: the field is among the blank rows.

## Two shell faults found on the 16:25 build (coordinator, 24 Dec)

- **Blank Properties rows (12 norms).** `collectTreeItems` kept only tree items, so a section nested in a section was dropped without a word. Cured by `collectTreeSectionRows`; patch `site-display-faults-sections-frozen.patch`. The guest had sent all rows, the earlier entry "guest side" was wrong.
- **A click on an outliner row selected nothing, in any norm.** A section nested in a row renders as its own tree without the pick binding of the tree around it. Cured by `treePick` in the interpreter context; patch `site-display-faults-pick-frozen.patch`. The law fails without the change and passes with it.

## Round on port 8794 (build of 16:25), 16:30-17:32

Script: `site-round-sweep.js` (paste in a site page, then `__sweep([...norms])`, read `__all2`).

- No load-time notice or console fault in any norm.
- EN 1993 act-b1-g M_y,k 40 -> 200: SLS deflection 30% -> 115% fail, LTB 25% -> 91%, fire 29% -> 107% fail, bolt shear 20% unchanged (as expected).
- Own section for every kind tried: EN 1991, 1992, 1995, 1997, 1998, DIN 4108, 16798, 18599; EN 1993 except the two below; EN 1999 member, connection, sheet, shell, fire, fatigue.
- No own section ("Select" sub-row does nothing): EN 1990 G-sup, Q-office; EN 1993 sec-heb240, act-b1-g; EN 1994 beam-B1-stud-0; EN 1996 chase-1; EN 1999 sec-i120.
- Formerly deadly selections (EN 1993 fire-1, EN 1997 slope-S1/upl-U1/wall-W1, EN 1999 fire-1) are fine.
- Overflow 129/128 nodes, Properties: EN 1993 member-b1 with Document open (1600x2400, one click); neither another selection nor reselecting recovers; "Try again" recovers but then leaves member section 3/27 or Document 0/38 rows.
- Not covered: VDI 3805 and ISO 16757 entity selection (no Properties window; both load without notice or fault).

## Final round on port 8794 (builds of 17:36 and 17:52)

- Heading click gives an own section and marks the row: G-sup, Q-office, beam-B1-stud-0, chase-1, sec-i120, mat-6082, ins-1, sec-heb240, act-b1-g, one member per norm with an outliner, EN 1997 pile group, lab series, water regime (build of 17:36).
- Edits recompute (both builds): EN 1992 width b 300 -> 600, EN 1996 thickness 365 -> 182.5, DIN 4108 area 40 -> 20.
- DIN 16798 Properties tree at height 0 (17:36): fixed in the 17:52 build; the whole body scrolls into view.
- Stacked windows EN 1992, 1993, 1994, 1996, 1998, 1999, DIN 18599, 16798 (17:52): nothing squeezed in the healthy state.
- Forced core fault, EN 1996 (17:52): notice with Reload in all six windows, bodies visible and inert, Reload restarts the app. Open: the Outliner body has height 0 under the notice, and the notice text and Reload link overlap body content in Properties, Reduction factor and Checks.

## Endless "Evaluating…" (EN 1993 showcase)

Cause: on wasm the check evaluation is cooperative and advanced only while a window was painted (16 ms per paint, `step_background_from_source`). No turn was requested afterwards: the last turns answered `idle`, `nextWake` null. Scrolling the checks window finished the run.

Fix (written, not built): `semio_framework_job::deferred` holds unfinished runs; the reactor advances one 16 ms slice on every turn without input, answers more-work while any run is pending, repaints the surfaces that read it when a run ends or every 500 ms, and abandons a run without progress for 64 slices (open rows "Check not evaluated"). A superseded or cancelled run ends. Frozen tree: `site-display-faults-settle.patch`.

Open: each window owns its own session (`window:<id>`), so one edit evaluates the document once per window that reads the report (checks, outliner, properties, viewport, diagrams). Sharing one session per instance and revision is not contained: the selected-run reservation and the drag overlay (a different document in the same window set) depend on the window owner. The cost per window was not measured separately.

## Trap during an edit: no lost-core notice (patch `site-display-faults-lost-trap-frozen.patch`)

A wasm trap is not the guest's terminal poll. The shard worker of the deployed build answers the request with the error and stops there: no `trap` message, no dead actor; the input ledger only says the edit was not confirmed. Live already routes it (`isGuestTrapV1` -> `trap` -> `onActorDead` -> guest recovery: the program restarts and reopens its documents; the killing input is not repeated, it gives up after 2 crashes in 30 s). The patch brings the frozen tree to: trap -> instance-lost notice with Reload. Stacks on `site-display-faults-lost-frozen.patch`; `git apply --check` passes, every patched file transpiles, the worker text parses, not built or run.

## Load check per norm and EN 1994 fire timing (port 8800, build of 24 Dec 17:53, load ~16)

- 60 s untouched, default and one further example: all 15 default documents settle. Still "Evaluating" in "Full showcase example": EN 1992 (122/131), EN 1993 (109/110), EN 1994 (53/54) — the settle bug whose fix is not in this build.
- VDI 3805 "Demo", Attributes window "could not be drawn": surface usage 129 nodes > 128 (headless 1600x2400). The window source changed after the build; re-check on the next one.
- EN 1994 default document: open fresh -> fire rows with values 5.2 s; rating R60 -> R90 changed row after 1.1 s, settled 1.3 s; column C1 outer size 400 -> 440 mm: outliner row new after 0.8 s (97 % -> 86 %). Page stays responsive (longest frame gap 140 ms).
- EN 1994, row "Fire resistance of the composite column" shows "— 0.000 / 0.000" before and after all three: no value, no visible reason. No heat field / fibre run is exercised by the default column.

## Next site build with the display-fault patches (25 December)

Run the `modules` step, never `bundle` alone: the shard worker (the notice for a lost core) is built by `modules`. `T` is this ticket folder.

```sh
# 1  Rust, into ~/norm-frozen, each only if the sync has not brought it (check with --check first; a refusal means it is in)
for p in integer-fields base-reds inverse-rows open-example-frozen vector-rows refusal-words-rust; do
  git -C ~/norm-frozen apply --check -p1 "$T/site-display-faults-$p.patch" && git -C ~/norm-frozen apply -p1 "$T/site-display-faults-$p.patch"; done
# 2  TypeScript, into ~/norms-web (ends with site-display-faults-lost-terminal-frozen.patch)
sh "$T/site-tree.sh" --dry-run && sh "$T/site-tree.sh"
# 3  link the cores
sh "$T/booked.sh" 5000 4 sh "$T/web-cores-all.sh" norm-energy norm norm-eurocode norm-eurocode-materials norm-eurocode-structural
# 4  transpile, modules (with the worker), registry, bundle, assemble, check, serve on 8794
sh "$T/site-final.sh"
# 4b only if a core did not change (site-final skips it): force its modules step, then 4 again
sh "$T/booked.sh" 1500 2 sh "$T/site-build.sh" ~/norms-web-cores --only <name> --force modules
# 5  proof that the worker carries the notice: every line must print 1 or more
grep -c "terminalActor || isGuestTrap" ~/norms-web/.out/norms/site-final-5/🔌️plugin-modules/🧵️shard/🟨️shard-worker.js
# 6  browser check on 8794, then
sh "$T/site-publish-copy.sh"
```

- `open-example-frozen` (undo without a user edit keeps the opened example) changes the framework plugin instance crates: every core relinks.
- `inverse-rows` changes only EN 1994, EN 1998, DIN 18599 and VDI 3805; `integer-fields` and `base-reds` change the shared norm crates: every core relinks.

## Browser round on the new build

In the page, with `site-round-recheck.js` loaded: `await round.settle()`, `await round.integers()`, `await round.overtaken()`, `await round.catalogue()`, `await round.zeros()`, `await round.unsafe(["en1992"])` (one norm per call; table and hand cases in `site-unsafe-page-cases-2026-12-25.md`). By hand: keyboard on a slider grip (arrows, Enter, Escape as the hint says), VDI 3805 "Demo" Attributes window is drawn.
