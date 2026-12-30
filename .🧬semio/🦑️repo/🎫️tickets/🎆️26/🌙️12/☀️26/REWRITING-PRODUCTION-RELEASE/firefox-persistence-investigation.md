# Firefox persistence investigation

The initial stock Firefox release harness used DOM `click()` for Apply. The browser document attachment is intentionally armed only by `pointerdown`, `keydown`, or `drop` before observing the first edit (`watchFirstDocumentEditV1` in ShellHost/browser-documents). A DOM `click()` does not synthesize those preceding input events. The Chromium control used actual input. The zero-row IndexedDB observation is therefore not sufficient to establish a browser persistence defect; rerun with actual browser input.

The browser document records open `semio-browser-documents` and write the head and archive together in a strict-durability IndexedDB transaction. The folder claims a Web Lock before processing a document request; transaction errors are caught and logged as `[browser-folder] request failed`. No source changes were made pending the native-input result.
The real-input rerun passed in `20261227T020031269Z-23937-z11bid`. Firefox 162.0.1 enabled Apply in 3,938 ms. The harness pressed Enter through WebDriver BiDi, observed browser save and reloaded to the applied state. The original zero-row observation was a test-harness false positive.
