# Small Worker Core Receipt

The official English worker delivered the 1,116-byte staged core2 before `Network.streamResourceContent` could attach. The observer now uses the real staged file size: at most 64 KiB is read with `Network.getResponseBody` only after `Network.loadingFinished`, subject to direct same-origin 200 delivery, canonical base64, exact decoded size, and the existing SHA-256 comparison. Larger cores keep streaming and never request the buffered response body. Evidence records small, buffered and streamed byte totals separately.

The synthetic lane regression and existing worker CDP regression passed: 4 tests, 17 assertions. They cover the 1,116-byte success, bad encoding and length, wrong bytes, non-200, foreign origin, redirect, and a core above the limit remaining streaming-only. No browser was started; a fresh official run must verify the live CDP behavior.
