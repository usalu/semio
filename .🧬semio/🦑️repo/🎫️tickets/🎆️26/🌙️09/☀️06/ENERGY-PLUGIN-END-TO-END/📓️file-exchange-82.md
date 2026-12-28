# File exchange acceptance

Case 82 against the staged Pages folder passed 19/23 checks with no console errors. epJSON, IDF, gbXML and XML imports produced the expected models; exported epJSON and IDF reopened with expected geometry. Wrong XML left the model unchanged. The IDF file chooser filter omitted `.idf`, although programmatically selecting it opened the model. The two gbXML notices and wrong-XML refusal were not observed.

The chooser omission is a shell defect: its accept list joined catalogue extensions with editors' further Open extensions but omitted each editor's own natural extension. The live shell now includes natural extensions, covered by the existing neutral open-with fixture and a focused test. The repository test-file request timed out after 300 seconds, but isolated repo-wrapped Vitest subsequently passed the exact test file: 15/15 tests. This change is not in the staged Pages build.

The notice failures require more investigation. The Energy natural decoder declares a warning for skipped or approximated objects and a refusal for non-gbXML XML. The shell's small-file branch uses `importAppMedia`, which does not supply the natural-source notice callback; only the oversized paged branch passes that callback. The generic completion notice can also replace a transient notice. The browser evidence does not distinguish an absent notice from a transient notice that disappeared before inspection; it does not justify changing the fixture's expectations.

Existing Energy editor unit tests establish the decoder's refusal for foreign XML and creation of a lossy-import notice, but do not exercise the small-file host transport or display. They cannot establish whether the staged browser's warning was lost or transient. A focused host test needs to model both the media response and notice presentation before a product fix can be justified.

## Early notice observation

The focused `82-notice-probe` installed a MutationObserver on the actual `[data-notice-code]` host before either chooser opened. On the staged site it observed the following full notice history, with times from page navigation:

| File | Time | Code | Text |
| --- | ---: | --- | --- |
| gbXML | 8209 ms | `shell.documentTransfer.file-opened-converted` | Converted and opened “imperial-two-rooms.xml”. Anything that could not be imported is listed in the document’s issues. |
| Foreign XML | 11907 ms | `shell.documentTransfer.file-open-failed` | “notice-foreign.xml” could not be opened; the current document is unchanged. |

The gbXML model opened, and the foreign XML preserved that model. Neither energy-specific warning nor energy-specific refusal appeared in the observed DOM history, even transiently; the hard notice assertions failed. There were no console errors. The test records host-visible DOM changes rather than proving whether a notice was produced internally and replaced within one rendering batch.

## Structured small-file refusals

The MediaIn channel adapter previously flattened a decoded fault into an ordinary error. It now preserves decodable faults as `SemioFaultError`, retaining the old text fallback for undecodable bytes. The small-file opening path captures the final structured non-secret refusal after secret retry and shows it on failure; successful converted-file notices remain unchanged. The native media projection calls payload errors `media.payload`, with the Energy refusal code in the message, so this preserves the diagnostic but does not by itself establish the declared Energy-specific localized wording.

The fixture-backed channel adapter and secret handling tests passed 7/7 in isolated repo-wrapped Vitest. The first attempt used jsdom and a registration-only file, which did not execute the suite and exposed an existing cross-realm byte-array assertion; the actual suite under node passed. The host presentation branch still requires an integration or rebuilt browser check. Successful lossy-import notices are a separate unresolved path.
