# Archive trace owner repair

Native compilation found two calls to absent `LadderRef` methods. The retained Base capture 19590f953368 contains both calls and lacks the definitions. The live maintenance caller now uses the actual ladder owner's `document_archive_load_is_live` and `document_load_diagnostic`, preserving the runtime opt-in and ten-second cadence. The diagnostic reports real retained archive and replacement states with their actual grant. Stall expiry is unchanged.

Source inspection confirmed both methods exist in the ladder owner. No native build was launched; the repaired live source requires a fresh capture and compiler verification.
