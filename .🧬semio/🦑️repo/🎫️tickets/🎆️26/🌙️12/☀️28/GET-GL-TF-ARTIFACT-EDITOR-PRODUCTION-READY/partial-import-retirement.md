# Retiring partial glTF imports

The renderer imports a glTF selection under the mounted app instance while preserving the newest Open. A partially dispatched selection now gets a dedicated cleanup dispatch under that instance even when the selection itself has retired. The batch holds its import lane until the cleanup answer, keeping the previous cleanup from removing the next selection's staging. Refused transfers also clean up before preserving their original rejection.

The framework assembles chunks and the glTF editor separately collects whole files and sidecars. For glTF multipart files React uses the same exact framework reservation as the WGPU shell. Every file gets its own run and every chunk names that run. Cancel or refusal retires the matching framework reservation before requesting the guest's `importAbort`. A successful last chunk consumes its reservation automatically. Single-chunk files need no staging control.

The mounted actor fixtures proved that a newer Open cannot dispatch while the older import's cleanup is still waiting for its terminal. The test covers a transferred whole file from a multi-file set and a held first page from a fragmented file. The fragmented test verifies the exact reservation arguments and the run on the admitted chunk. The helper also verifies distinct reservations for identically named multipart members, successful final-chunk behavior, cancellation before and after submission, and preservation of the original refusal.

Source tracing confirms both React dispatch routes reach the existing framework staging actions without requiring a guest action of the same name. The renderer fixtures model the transport receipts. Native execution and the shipped packed-browser test still need to run against the current source cut. The [native decoder report](import-decode-cancellation.md) separately covers decoding after assembly.

Verification passed in 57 file-intake, 19 media-import and 3 terminal tests. The local mounted case checks the same reservation, chunk, cancellation and guest abort ordering as the browser actor case.

The local bridge now waits for each admitted operation in a multi-file document set to settle. If a member is cancelled or refuses to land, the host stops feeding later files, takes the existing cleanup path, and preserves the original notification. It keeps the mounted cancellation owner through final settlement for Open and Add. The mounted regression previously dispatched the sidecar after cancellation. Both cancelled and successful receipt cases now pass in the 59-case intake suite.
