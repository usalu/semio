# Machines, updateWorkshopMachine and import scenarios (status: INCOMPLETE, no full green run)

Generator: `gen-actions-machines.py` (uses `mlib.py` for OBJ, STL and parametric STEP stock files, template `box-unit.step`). Output: `process-actions-machines-all.json` (361 steps, one browser session; also the per-area files `process-actions-machines{,-metal,-concrete,-robotic,-update,-import}.json`). Run: `V=m PAIRS="machines-all:9571" ./run-actions.sh`.

Why only partial evidence: every run waited 15 to 60 min at the host capacity gate (memory starvation), the hub changed twice (ac35657e, 0d437449, then a rebuild at 02:55), and `$T/🗑️generated` was wiped at ~02:51 by another agent (reports and live logs of the best runs lost). The last run (pid 29009, tag m-machines-all) was SIGTERMed (`fin 143`) right after admission. Surviving logs: `run4-live.txt` (+ `run4-step16.png`), `run5-live.txt`. The remaining rows come from log lines read during the runs; counts of lost runs are not reproducible.

## Scenario design (what the generator does)
- Machine rules gate placement: the Catalogue row of a capability shows `needs stock height <= 65mm (have 300mm)` and has no Place capability button when the stock violates a rule. So a suitable stock is generated per machine: a parametric STEP box (clean 6-face B-rep, imported through Load Model, dims chosen from the rules, volume below 5e-5 m3 where possible because the readout then switches to 5-digit scientific notation `4.0500e-5 m3`; otherwise the 4 decimal readout hides small removals). Stocks: timber slab/beam for wood, plate for metal, block for concrete, plate for robotic.
- Each capability: Load Model (stock, imported volume asserted) -> install the machine through its Workshop row (import resets the workshop to the 3 generic machines) -> arm Place capability in the Catalogue -> real pointer click on the viewport -> assert exactly one step added, utility back to `select`, volume direction (cut/drill down, attach up, Screw Gun unchanged because the screw is embedded), exact before/after recorded.
- updateWorkshopMachine = select machine in Workshop, edit parameters/label in Inspection.
- Import: OBJ, STL valid + garbage; TXT, JSON valid + garbage through both Load Model and Import Document.
- Preload change: `actions-preload.js` `steps()` regex now accepts scientific notation (`4.0500e-5`).

## Results that were observed (exact values)
| step | feature | result |
|---|---|---|
| explore E7/E8 | file types | Import Document accepts `.semio-archive`; Load Model accepts `.stp,.step,.obj,.stl,.glb`. JSON and TXT are in neither list. |
| U1 | Catalogue rule gate | pass: `Circular Saw — Crosscut needs stock height ≤ 65mm (have 300mm)` on the 3x0.2x0.3 m beam, no Place button |
| U2-U6 | updateWorkshopMachine | pass (old and new hub): Inspection shows Blade Diameter 0.184, Kerf 0.002, Max Cut Depth 0.065; editing Max Cut Depth to 0.35 removes the rule note; editing Label renames the Workshop row (`Circular Saw Pro`), parameters persist |
| U7 | edited machine placed | pass (run 12/12 on hub ac35657e and U1-U7 on newer hub): Kerf 0.1 crosscut, 4 steps 0.1740 -> 5 steps 0.1727 (dVol -0.0013) |
| U8 | Undo after the placement | pass on the older hub (4 steps 0.1740); FAIL on the newer hub: `no button: Undo` (HISTORY section missing from the Actions panel, see `run4-step16.png`) |
| W.01 | Table Saw Rip on 0.04x0.04x0.018 m STEP stock | pass: 2.88e-5 -> 2.368e-5 m3 (-5.0e-6), 0 -> 1 step |
| W.03 | Chain Saw Rough Cut on 0.2x0.2x0.1 stock | pass: 0.0040 -> 0.0038 |
| W.05 | CNC Router Pocket | pass: 2.88e-5 -> 2.6208e-5 (-3.0e-6) |
| W.06 | CNC Router Bore | pass: 2.88e-5 -> 2.6764e-5 (-2.1e-6) |
| W.07 | Doweling Jig Dowel (attach) | pass: 3.2e-5 -> 3.3005e-5 (+1.0e-6) |
| W.08 | Screw Gun Screw | step added, volume 4.95e-5 unchanged (screw embedded: rule requires stock height >= screw length). Assertion changed to "unchanged" |
| W.00,02,04 | Circular Saw, Band Saw, Drill Press | passed in earlier runs on the older hub (steps added, volume down); exact values lost with the wiped logs |
| metal, concrete, robotic groups | 22 capabilities | ran on hub 0d437449 with 0 to 1 failing steps per group, all caused by the test side (see below); values lost with the wiped logs |
| Import OBJ/STL/JSON/TXT cases | formats | NOT verified in a clean run (see defects) |

## Test-side problems found and fixed in the generator
- 4 decimal readout vs expected stock volume (0.00135 shows 0.0013/0.0014): import settle now tolerates 6e-5.
- Workshop/Catalogue trees are virtualised: rows beyond the first expanded sections are not in the DOM; the generator now expands only the needed section.
- Load Model request waits 240 s for the picker after ONE click (repeated clicks queue several pickers). A request is delayed up to ~2 min behind busy guest turns.

## Defects / observations (root cause status)
1. **OBJ/STL-imported stock cannot be edited (observed, not root-caused):** a cut on an OBJ-imported box (45 mm) gives `1/1 Steps · Preview failed`. `build_preview_cache` swallows the replay error (`Err(_) => (None, None, false)`, `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🦀️.rs:176-182`), so the user sees no reason. The same operation on a STEP-imported box works. Suspect: triangulated planar faces from `ObjSolidImporter` in boolean replay. Needs the kernel error.
2. **JSON and TXT imports have no UI route (observed once, explore run):** declared as import counterparts (`🌎️hub/🧩️compositions/🏭️process/🧩️component/🔣️.json` ~7098-7145) but pickers accept neither; a valid TXT (process DSL) and JSON offered through Import Document / Load Model gave no document change and no notice (silent no-op). Not re-verified.
3. **Undo/HISTORY actions missing after a placement on the newer hub (observed in `run4-live.txt`, U8):** not isolated (regression vs hub ac35657e).
4. Screw Gun and other embedded fasteners change no volume by design.
5. Infrastructure: capacity gate starvation (requests wait up to 60 min, runs SIGTERMed), and wiping `$T/🗑️generated` destroys all evidence.

## Counts
Verified green: update scenario U1-U7 (7/7, plus U8 on the older hub); wood W.01, W.03, W.05-W.08 (5 capabilities plus the Screw observation). Not verified in a retained clean run: remaining 22 of the 29 capabilities, Generic Saw/Drill/Attacher, OBJ/STL/JSON/TXT import cases.

## Next run
`cd $T && V=m PAIRS="machines-all:9571" ./run-actions.sh` after the hub rebuild is published and while no other run holds the gate; then `python3 mreport.py`.
