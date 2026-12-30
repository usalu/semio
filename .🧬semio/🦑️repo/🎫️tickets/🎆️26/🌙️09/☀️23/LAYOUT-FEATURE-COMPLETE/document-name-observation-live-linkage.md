# Document name observation and live host linkage

The authored DocumentLibrary name owner is present and the shell uses it to observe the current browser document’s stored title. No production source edit was needed. The [neutral event fixture](document-name-observation-fixture.json) and JSDOM subscription witness cover reordered initial and rename reads, a superseded rejection, a missing document, and completion and notification after the observer closes. The repository test run `20261227T073856033Z-44483-801gdt` passed.

The live Layout entry run `20261227T073856031Z-44484-qk3uud` linked 2,304 modules. The DocumentLibrary name module resolved, with these other live source gaps:

- Missing exports `appCommandInvocation`, `gestureWindowV1`, and `hostedContributionReceiversV1`.
- Missing modules for the Board2dHost keyboard, ShellHost command owner, World3dHost drawn scene, and shell store command drafts.

The current gesture owner and its tests use `windowGestureRunningV1` for an explicitly addressed window. The older retained `gestureWindowV1` scanned an ordered list of candidates, including other mounted windows. The outstanding caller needs the authored window-routing update. Restoring the old export alone would preserve the older cross-window key semantics.
