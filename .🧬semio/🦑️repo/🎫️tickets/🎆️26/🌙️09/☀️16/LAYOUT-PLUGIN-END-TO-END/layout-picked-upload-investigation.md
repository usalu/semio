# Layout Picked Upload Investigation

The retained import worker in `🎞️reserved-import-job/🦀️.rs` admits and scans the picker, verifies only image signatures, then deliberately faults at EOF. It does not publish an unverified link. The existing canvas-drop command shows the CreateLink and CreateFrame construction idiom, but its native-artifact path initializes dimensions and hash to zero or empty; it cannot be reused as a verified picked-image receipt.

A complete implementation still needs a bounded image metadata parser for each admitted format, staged upload open/page/poll/commit with retained receiver accounting and cancellation, and publication only after a committed receipt matches the owner and length. The reader must preserve the initial header in the uploaded stream. The document and link origin must remain scoped to the current reservation. Existing IDML handling must remain independent. No implementation or validation was completed in this investigation.
