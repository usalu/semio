# Disabled owner-bound lifecycle input custody

The isolated input custody stage `🗑️generated/bim-pane-owner-input-custody-stage/review.json` has SHA-256 `800bd5897d8cd44f32503aa2064907b131af44f72e2d15b3fc8a15aad9cdcb1b`; its funded retirement follow-up `🗑️generated/bim-pane-owner-custody-retirement-stage/review.json` has SHA-256 `b5881c4668365e2aa288bf101188dbf0559bf7138ebc03ad30b9284be9f7abef`. They follow the disabled owner-key fence seam and do not touch active files.

The private one-slot candidate retains a bounded copy of the exact input lifetime key, sequence, epoch, action, window id and kind after checking the actual live NativeCloseKey and cell allocation. An exact retry is distinguished from a conflicting occupied slot. New storage is funded before mutation, and retry comparison consumes bounded fuel. Owner-matched discard uses the retirement budget even after the original work deadline.

This is input custody, not window authorization: the payload's expected id/kind are deliberately not accepted as independent scope. The existing mounted-surface roster lease can provide a bounded local scope only while the matching committed mount is still present, but it does not prove Worker transition ordering or establish close after roster removal. A future stable roster cursor and authenticated Worker-owned ordering must be coupled to this retained input before calling the fence. The WIT dispatcher still refuses the event, the seam gate is false, and no applied/rejected terminal is emitted.

The source-bound tests check the actual rejection, funding and owner comparisons; SQLite vectors cover denied input cases. No native type check or scheduler execution has been run.
