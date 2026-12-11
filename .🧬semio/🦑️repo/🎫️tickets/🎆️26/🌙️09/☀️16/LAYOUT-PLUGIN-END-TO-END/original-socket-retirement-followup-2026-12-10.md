# Original Socket Retirement Follow-up

The current socket path now cancels and retains active work for repeated same-ID open, invalid read, and publication refusal. `DocumentOriginalWork::drop` requests cancellation instead of aborting the worker, so socket teardown no longer directly aborts source closure.

One live-socket edge still distinguishes a local detected error from an observed settled worker terminal incorrectly: `DocumentOriginalWork::next` synthesizes `OriginalError::Corrupt` if its local page-position check fails. The parent treats every `OriginalError` as terminal, removes the work, and publishes the error. The worker may still own the source; Drop now requests cancellation but detaches its settlement from the live socket. Route that local error through cancellation and delayed terminal handling, or carry explicit settlement provenance. This is a defensive integrity path; source review has not shown that an ordinary valid page can trigger the mismatch.

The only remembered cancel-ack ID is updated after a closed or missing worker event was observed and its publication succeeded. Unknown IDs receive an invalid-request error. The active target process chain was still at the Nx executor in the process-name snapshot; no Vitest process or terminal result was observed.
