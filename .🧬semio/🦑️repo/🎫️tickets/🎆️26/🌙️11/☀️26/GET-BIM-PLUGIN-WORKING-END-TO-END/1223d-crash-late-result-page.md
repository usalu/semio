# 1223d crash: late acknowledgement of a superseded result page

Cause (by reading `~/.l/3f08/c/f2b82607ee75`, not reproduced):

1. An operation has presented a `Fault` page (a cancelled section or camera command ends with one) and waits for the host's acknowledgement.
2. A document load runs `supersede_acknowledgement_waits`, which closes that operation. The stage becomes `Retiring` and the page's source authority is released step by step.
3. The host's acknowledgement arrives late. `acknowledge_typed_operation_result` calls `terminal_publication()` before it checks the stage, which reads `page.bytes()` of the closing page and panics. The media import reads the same method.

Patch `1223d-crash-late-result-page.patch` (`patch -p1`, dry run clean on `~/.frz/bim` and the live tree; not compiled):

- `terminal_publication` never reads a retiring page: cancelled if the operation was cancelled or superseded, nothing after an ordinary acknowledgement.
- `TypedOperationResultPage::bytes` returns an empty body for a closing source or projection instead of panicking.
- Only an operation in `AwaitingAck` is offered for presentation (a retiring, unpresented page could reach `present()`).
- Laws: `a_closing_original_page_lends_no_bytes_and_never_panics` (every lane) and `retained_document_load_supersedes_presented_pages` (progress and cancellation page).

The laws do not start a real background check, section or camera command: all of them end in one of these two page kinds of a mounted typed operation.
