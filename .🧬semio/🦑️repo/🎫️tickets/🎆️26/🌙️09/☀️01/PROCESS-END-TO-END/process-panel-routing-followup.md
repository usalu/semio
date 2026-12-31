# Process panel routing follow-up

Source-only trace; no product changes or tests. The release compiler was not started.

## Result

A panel-origin invocation of either internal command with no addressed window has a confirmed source-level gap. Browser reachability remains unproved: a scan of Rust, TypeScript, and JSON in the Process plugins found neither action identifier emitted by a Process control, apart from registrations, decoder, routing contract and test invocations. Therefore this is not evidence that a shipped browser gesture currently invokes those commands, nor evidence that all possible callers address a window. No narrow production patch was made: it would require coordinating capture authority with both routing and publication, and a current-host acceptance test.

## Trace

- Process editor main Rust file lines 199–200 registers the commands, and lines 552–553 declares them as internal View actions. The action bridge decodes their machine/capability plus surface readiness or support coordinates in editor-impl lines 387 and 404–407. Their command handlers in placement/tool-steps lines 207–210 and 330–336 validate input then delegate to place-capability.
- Both edit and play editor implementations wrap these commands in PlacementWork (edit editor-impl lines 154–160). The placement owner is registered for the Workpiece window kind in transient/placement lines 69–72.
- The framework ViewModel for_panel projection explicitly clears window_id and active utility (manifest/view-model lines 251–254). placement_window_id in Workpiece lines 1038–1049 accepts an unaddressed panel only if allow_sole_window is true and precisely one Workpiece exists. The from_panel list at transient/placement line 144 omits both commands; line 145 returns before either match arm (spray lines 163–176, floor saw 217–219), leaving the reducer utility effect without fixture transient.
- The omission also occurs in the explicit Workpiece-owned ephemeral write list at line 330. Adding only the first list is insufficient: the alternative line 335 calls addressed(view, next) against an unaddressed panel. The explicit write path must target the resolved Workpiece.
- There is an additional host requirement: EditorApp forwards retained_window_transient_target to ArtifactEditor (framework plugin declaration editor-app lines 124–125); the trait default returns None (artifact-editor-trait lines 217–219), and neither Process editor implementation overrides it. Typed command capture lines 112–128 thus captures from the panel view, while typed operation publication lines 440–445 requires an exact captured window authority. A correct fix must infer the same sole Workpiece before capture and retain the no-target behavior for multiple or zero Workpieces; otherwise publishing the inferred write is rejected or risks crossing window ownership.

## Acceptance still needed

Exercise the actual browser panel control or prove its dispatch contract, then independently verify valid and invalid fixture edits for each action with one Workpiece; no write with zero or multiple Workpieces; exact addressed instance isolation; stale or cancelled actions; and host publication plus pointer commit. A test solely of the command allowlist does not cover captured authority or browser reachability.
