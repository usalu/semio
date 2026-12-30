# 🎯️ Camera position constraints

A frame prior is an undoable capture fact, not an edit of the already reconstructed trajectory. A position control must say it affects the next reconstruction and initialize all three coordinates from a stored prior or a recovered pose, so editing one coordinate never invents the others. A fixed prior constrains all three coordinates; changing one coordinate should preserve file name, time, orientation, depth, mask and geographic metadata. A missing frame, non-finite number or invalid axis must be refused. The current model must remain intact until a new reconstruction succeeds.

Implementation spans the ingest command, Model window controls, action bridge, manifest and retained command registration. Frame IDs should be passed explicitly so selection changes cannot redirect an in-flight edit. The engine aligns a reconstruction using at least three camera centres, so one fixed centre does not independently establish a full coordinate frame.

## Implementation status

The live checkout contains a frame-targeted `setCameraPosition` command and three Model window inputs. An edit seeds a missing prior from the recovered camera, changes one component, fixes the position, and emits the existing undoable `SetFramePrior` mutation. The UI explains the next-run effect. An existing prior can be edited before reconstruction; no controls appear without either a prior or an estimated pose. A JSON fixture and Rust test specify the three axis edits and preservation of other prior facts.

This work was mirrored into the component snapshot after the first candidate source capture and has **not compiled or run**. The coordinator will compile it in the second candidate. `repo cargo check` waited for machine capacity and was cancelled to avoid competing with the release build; `repo format --check` could not find the pinned prettier. Test-file Rust admission also failed as documented in blocker g1-m01-138. Browser testing remains necessary, including action dispatch, undo/reload, and running reconstruction with three fixed camera positions.

The schema and route review found the four required action arguments declared; the action bridge converts the number, the command enum reaches the handler, and the retained artifact route and Migrated classification are registered. Browser dispatch and durable undo/reload remain unverified.
