# Clipboard browser coverage

The bilingual Forms journey `copy, cut, paste, duplicate, delete and reorder by keyboard, each undone` already covers selected-anchor placement. It restores the real journey form, grants browser clipboard permissions, copies `name` with `ControlOrMeta+C`, checks its localized label in the real clipboard, selects `stars`, pastes with `ControlOrMeta+V`, and asserts the new block immediately follows `stars`. It then undoes the paste. A cut-and-paste step similarly checks placement and undo. The suite is declared for each configured locale.

Source: `🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/📋️forms-journeys/🟦️.ts:770`; clipboard permission and read helpers are in `🧰️driver/🟦️.ts:279`. This is source coverage, not a passed result on the current Wasip2 build. No malformed or incompatible clipboard refusal journey was found; its user-visible result needs browser observation before adding an assertion.
