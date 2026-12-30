# PDF Replace on one search hit

The page editor now resolves a single hit’s page from its existing object ID before parsing page objects. Invalid page references return the existing stale-hit fault. Replace All still visits every page. For each visited page it evaluates optional-content visibility against the objects already parsed for that page and clones page operators only when a visible, displayed match is about to be edited.

The repository content-operations test builds three pages with the same matching text, targets the middle page, rejects a bad reference, writes the PDF, and checks all three pages with lopdf. The shared neutral fixture specifies which page changes. Independently generated equivalent output was checked by both MuPDF and pypdf. The pinned Rust parser and repository diff check passed. The full component test and browser interaction are pending. The separate exact-source Rust model checks page visitation and edit/refusal ordering with modeled page and paint dependencies.

The existing displayability check computes the column layout and paints the requested page. The retained Find handler’s upstream match scan has its own bounds and continuation.

The exact-source Rust model reached normal memory admission and waited at the enforced disk watermark. It was stopped at 04:38 UTC before rustc ran. The independent PDF-reader expectation and pinned syntax checks remain the executed checks for this change.

At 05:02 UTC the detached native model compiled the live replacement function and its text matching helpers with the pinned Rust compiler using modeled page and paint dependencies. All four assertions passed. The baseline with the original traversal restored failed three visitation assertions: the sample single-hit command made six page visits across two discovery passes. The current command visited one page. The remaining test confirmed that previously staged edits survive a later refusal. The full crate and browser gates remain pending.

At 05:13 UTC the pinned native model verified the follow-up that reuses the layout and the display check across the batch. All five tests passed with the current extracted implementation. The baseline failed four tests, with the partial-edit ordering control passing in both runs. The new fixture spans three pages and requires one layout construction and one display check for each page with a matching edit. The proof uses modeled paint and page dependencies. Full assembly and browser acceptance remain pending. The native output is in `🗑️generated/replacement-batch-paint-native.log`.
