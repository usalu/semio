# Find descriptions on large notes

The canvas publishes a 400-character search description for each visible block. Previously it split the entire exported text into a vector and allocated a complete normalized copy before taking the prefix. The new implementation collects only the requested prefix, including for a single long word. It preserves Unicode scalar boundaries and the previous whitespace and truncation rules.

The language-neutral fixture covers nine cases. Python's text normalization agreed with every case in run `20261227T001728388Z-93420-x25gpe`. A standalone Rust probe compiled the exact production function from source with the same cases. All nine assertions passed in `20261227T001758745Z-94632-xk770o`. The Note workspace test and browser performance remain to be measured with the current guest. This change covers description generation. The widget's plain-text export and canvas projection still process their own inputs.

## Retained canvas full-text Find

React Find now accepts an optional owner-scoped asynchronous exact provider. Ink registers a provider against the current retained canvas document, scans visible text in bounded 4 KiB chunks, yields and checks cancellation, and retains short snippets and IDs only. Exact hits merge with the existing ranked fuzzy entries and use the same reveal action. Query and provider identity prevent stale results from being displayed after a query or canvas change.

The neutral fixture includes a token after 600 characters, a match split across runs, and hidden text. The independent JS oracle compares the visible retained text. Component tests cover an existing fuzzy label and delayed results across query and owner changes; cancellation is checked both before and during a long scan. One-worker Vitest passed 14/14 in run 20261227T010109177Z-92905-ghpyhl.

The required browser journey `find-long-text` is authored and checks a superseded query, a hit beyond the preview and viewport reveal. Its script passes Node syntax checking but the browser journey is not yet run: the available 6082 shell predates these renderer changes, and no new renderer build was started while Cargo is constrained. The release evidence list requires this journey. Native and other renderer behavior were not changed or verified in this tranche.

## Viewer Find reveal

The viewer shares the shell Find dialog. For a result already in the projected list, the old picker issued an editor `revealBlock` action. A result returned by the exact provider without a projected list had no picker at all. The real mounted Find input reproduced both failures in `20261228T054257438Z-57454-pjq1tp` using a token past 620 characters in a culled block. Viewers now reveal the retained visible block with their local camera and send no actions. The picker is installed for a shown canvas even if the exact results are its only results. Editors keep guest reveal and selection. Both cases verify the target stays visible through a same-document update. All 154 mounted tests passed in `20261228T054339414Z-64302-t3rqbu`.

## Exact Find reuse during camera movement

In the editor projection, 12 camera-only updates restarted an unchanged exact search 12 times. The mounted test observed 13 invocations in `20261228T060758178Z-78443-2c3tfg`. The provider now follows the immutable block collection and its mounted owner instead of the full camera/document object. The same test kept the displayed result and made one search across all 12 updates. Replacing the text triggered one new search and removed the obsolete match. All 169 mounted tests passed in `20261228T060849792Z-82955-bafnzn`.
