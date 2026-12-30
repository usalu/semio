# Offline byte ranges for cached Pages assets

The offline worker previously returned the entire cached body with status 200 even when the request asked for a single byte range. The neutral fixture reproduced this from the staged worker.

The worker now streams a valid single range from cached assets whose verified representation has a known exact length. It returns 206 and Content-Range, with the correct partial length, or 416 for an unsatisfiable request. HEAD returns metadata without a body. Multiple ranges, other units, and unmatched If-Range requests use the full response. Cores that may be cached in either encoded or decoded form also use the full response. MP4 and GLB have their appropriate media types.

The fixture covers a range spanning multiple stream chunks, open-ended and suffix ranges, unsatisfiable requests, HEAD, full-response fallbacks, and a decoded cached gzip core. Existing independent range-parser and MIME libraries agreed with the six range expectations and media type. All 76 launcher and offline tests passed, and a controlled release passed inventory and installed-byte verification after temporary promotion.

The previous Pages inventory contains MP4 and GLB assets. The [asset audit](draw-preview-media-assets-dec30.md) found shared catalogue and fixture references without proving that the Draw runtime fetches those exact files. This change verifies the common release worker's HTTP behavior. It does not claim successful playback on a real device.

The [keyboard Escape acceptance probe](draw-keyboard-escape-acceptance-dec30.md) now checks an exact production release and the undo/redo history of a cancelled draft when run. Its controlled oracle passed. The official build jobs were still in host memory admission, and the actual Pages checkout remains at the previous preview.
