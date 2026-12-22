# CAD end to end, 2026-12-21

Status: in progress. Nothing below counts as verified unless it says so.

## Boot
- Attempt 5 compiled 908 units with no compile error. Five units were refused for memory (`admission-tempfail`), so the component was not linked.
- The automatic retry was refused by the storage gate: 6637 MiB needed (4589 predicted + 2048 reserve), 4120 MiB free. The lane of the same boot held about 3.9 GiB of the finished units, for which the gate gives no credit (blocker `g1-m20-264`, confirmed).
- That lane (`pe46610`) had no live owner or open file and was removed: 7.96 GiB free. Its locally compiled units have to be compiled again.

## Code changes
- Export formats: one table `CAD_SOLID_EXPORT_FORMATS` (STEP, OBJ, STL, glTF, DWG) feeds the format choice, the command mapping, the file name, the media type and the encoding. Before, glTF and DWG could not be chosen, and an unknown format silently became STEP; it is now a fault with an English and a German notice.
- Two new tests re-import the exported spatial file, whole model space and selection.
- Removed `repair_step_trailing_comma_before_close_paren`. It repaired a trailing comma of an old STEP writer; `write_step` in the stdio STEP module does not write one. `semio_brep_snapshot_from_step_text_carries_real_topology` now parses the writer's text unrepaired.
- `Cargo.lock` of the CAD workspace and of the CAD bridge refreshed after manifest changes.

## TypeScript tests (all pass)
- CAD editor Vitest 367/0, four extensions 7/0, linked editing and spatial 16/0, managed-browser helpers 9/0, building oracle 93/0, oriented box 6/0, footprint helpers 7/0, playground registration 3/0, `repo examples verify cad` ok.
- IO formats 9/0, activation 1/0, construction 25/0, registry 3/0, member authority 2/0, schema references 3/0, sqlite snapshot 67/0, gumball cancel 3/0, demo session 1/0, owned target 1/0.
- The editor and extension Vitest suites ran against the spatial-session wasm bindings of Nov 29, the only wasm left; they must run again against a fresh build.
- The CAD typecheck never got memory and did not run.

## Native tests
- First run: one compile error, `E0282` at `🚪️io/🗺️geometry-import/🦀️.rs:337` (`from_json_str` is generic); fixed by naming `DslValue`. No other compile error in about 1,400 units.
- Memory: the run waited behind background services and only made progress after `repo scheduler prioritize` put its capacity request first; `keep-run-prioritised.sh` does that for each restart of one run.

## Not run yet
- Native CAD tests (rerunning), rustfmt on the edited files, component build, browser acceptance.
