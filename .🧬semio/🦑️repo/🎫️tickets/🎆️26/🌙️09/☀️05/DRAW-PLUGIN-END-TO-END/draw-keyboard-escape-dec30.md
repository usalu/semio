# Draw keyboard Escape ownership

Draw canvas metadata specified canvasCommitDraft as the keyboard cursor finish action but omitted its Escape owner. During an active keyboard draft the generic cursor defaulted Escape to finish, consumed the key and requested a commit instead of allowing Draw’s canvasEscape cancellation. The mounted test, using metadata read from the actual Draw source, reproduced that behavior before the fix.

Draw now emits escape: app in its canvas keyboard-cursor metadata. The neutral fixture specifies the expected Escape and finish actions; the test also checks Draw’s Escape keybinding. A mounted cursor test verifies Escape bubbles to the cancellation route and does not request finish, and SQLite independently checks the selected action.

Validation: full Canvas2d keyboard-cursor suite passed 66/66; the final source-bound and mounted pair passed 2/2. This is a source-bound React proof, not a rebuilt Draw runtime or native undo-history test.
