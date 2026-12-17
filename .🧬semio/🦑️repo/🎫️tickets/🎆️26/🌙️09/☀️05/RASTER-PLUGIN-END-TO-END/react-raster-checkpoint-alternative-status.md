# Raster Named Checkpoint And Alternative Workflow

The opt-in RASTER_CHECK_HISTORY_ALTERNATIVES=1 route in the existing normal React workflow imports the established PNG, makes a brightness adjustment as edit A, requests a named Check In, creates an alternative, makes edit B, switches between main line and alternative, and checks out the checkpoint. Each state compares the complete exported image against Sharp-decoded source or the independent opaque-white transformation. The workflow logs the visible dialog and history state and captures an accessibility snapshot on failure. Syntax passed run 20261213T103211430Z-90983-9k4l6x.

Before the first headed run, source inspection found a behavior to verify. the guest Check In button binds framework.checkin submit without a message, and the React funnel directly maps an empty message to check-in. The test deliberately requires a named-message dialog rather than assuming this route can supply one. A source comment describing a dialog does not establish that it exists.

## Headed results

Run 20261213T104139423Z-96563-skm1px verified source and A pixels, then failed on a harness selector that opened the Command group History tab; it is not product evidence. The selector was corrected to the footer button.

Run 20261213T104317913Z-97471-7ro69t on 6176 again verified the full source and A images. The physical footer History → Check In click produced a Commit Checkpoint row and disabled quick Commit with “Nothing to commit: make an edit first.” No dialog or input appeared during the 15-second wait. This is a red for named check-in through that public control, not a test of alternatives or checkout. The browser closed on failure. The captured accessibility snapshot and command diagnostics are in the run log.

## Fix and headed verification

The React shell opens an accessible localized Check In message dialog for the History action when no message is supplied. Explicit message-bearing actions retain their direct path. The captured document and window owner are checked before submission; cancellation, Escape, and an owner that has retired do not commit. The prompt clears when its owner retires.

Mounted dialog tests passed run 20261213T105339615Z-5126-irkbpx (2 tests), including German labeling and keyboard focus. The relevant shell and measure/action suite passed run 20261213T105009322Z-2776-wjupp6 (137 tests). The issued public action route test covers current/retired owner and explicit message.

Headed 6176 run 20261213T105528680Z-6243-tdpx99 passed. The visible Check In dialog accepted Raster checkpoint A. The alternative became Current. Full 512×512 RGBA Sharp-decoded exports matched the independent expected arrays for A, the newly created alternative, B, the returned main line, the returned alternative, and checkpoint checkout A. No browser errors were observed. The test verifies entry and submission of the name but does not independently inspect a serialized checkpoint message. Browser closed normally.
