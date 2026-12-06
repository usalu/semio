# Hub UI Classification Import

The retained Hub cut 8b4eb99fb3db failed with E0425 at the unconditional receiving-action call to `validate_ui_dispatch_classification`. The live source gated that function import to test and artifact-app-testing builds. The instance manifest already declares the window-kits dependency unconditionally.

The import is now unconditional, preserving the existing check that admits migrated interactive jobs and rejects other classifications. The adjacent sdk fault import also has production callers.

The focused language-neutral fixture and contract test failed on the gated import before the fix and passed afterward (one test, nine assertions). SQLite independently checks the fixture classification outcomes. No Rust compilation or full Hub build was run.
