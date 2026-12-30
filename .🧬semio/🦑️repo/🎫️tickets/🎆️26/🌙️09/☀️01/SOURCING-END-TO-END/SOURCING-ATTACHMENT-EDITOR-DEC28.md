# Sourcing attachment editor, December 28

## 08:38 UTC

The mounted Sourcing editor exposes English and German controls for device-file selection and HTTPS attachments. File selection captures the stock item identity. The browser checks the limits of the selected batch before reading any file, ingests the bytes in bounded chunks into its device media store, and sends a compact media reference to the retained native operation. The reference binds the URI, media type, length, SHA-256 digest and optional bounded EXIF hints. The upload path tests cover exact bytes and hash, batch preflight, cancellation around metadata processing, and delivery to the captured stock item.

The mounted Details panel can activate a representation and remove a user attachment or photo through the curated Artifact lane. It preserves the authored parametric model. The same mutation graph supplies inverse diffs for delete and change of active representation. Initial framing borrows cached parametric extents when ready, reads existing model bounds, or walks stored inline positions without materializing another vertex buffer. A cache miss uses the existing unit fallback.

The packaged browser gate now requires choosing the authored PNG with the real file selector in both desktop locales. It reopens the editor to verify persistence, reads the media manifest and chunks through a read-only IndexedDB transaction, and compares the SHA-256 digest and length with the original PNG. It then deletes the photo and undoes the deletion from the editor.

Twenty-eight Node tests passed at 08:37 UTC, including command registration, stage rejection cases, mesh cache topology and editor controls. Four Bun picked-media cases passed earlier. The 08:28 UTC browser source-link check visited 2,442 modules and had zero unresolved imports. Managed native compilation, browser IndexedDB, replay and the updated packaged gate are pending. OS drop and collaborative publication still require integration.

The managed component lane had no current build. It saw brief headroom under 350 MB around 08:32 UTC. The latest official fleet diagnostic at 08:22 UTC reported that the store could not be read. The Pages checkout holds the earlier channel 25 build.

## 08:59 UTC, bound file drop and collaborative publication

The selected stock item's attachment controls now expose a localized drop target. A native OS file is retained in browser memory beside the exact mounted UI intent. The file rides a private owner handoff through the local shell or hosted actor and answers the approved blob file request once. The native action receives the same stock ID it receives from the chooser. The command carries neither a file handle nor raw media bytes. Wrong file types and multi-file drops produce localized feedback. A scoped file gets published to its shared document after the exact attachment operation succeeds and the original document stays current.

The packaged gate now requires a second PNG with its own digest through the actual bound drop handler, plus the chooser PNG, and verifies both real IndexedDB manifests after separate reloads. The chooser also has remove and undo evidence. Nine focused Bun tests and 28 Node checks passed. The full Interpreter run included the mounted drop test and passed 336 cases. It found two separate regressions in number clearing and selection scroll positioning, and those have an implementation owner. Source linkage passed at 2,455 modules with zero missing imports at 08:58 UTC. The actual Chromium and native channel 28 run remain pending.

## 09:05 UTC, photograph dimensions and direct preview

The picked-media owner now extracts PNG and WebP dimensions from the existing verified first chunk. JPEG EXIF remains supported. The neutral fixtures exercise the three WebP forms, short and malformed headers, and receipt content. Fifty-seven focused Bun tests passed with 447 assertions, including independent sharp-generated images.

The native receipt accepts positive raster dimensions and keeps location and camera absent when the file supplies neither. Selecting a photo without a recorded camera now renders the image in Preview. Selecting a photo with a recorded camera still enters its 3D view. The renderer resolves stored image references through the device/document media resolver and releases the previous URL when the document scope changes. The packaged proof now requires actual browser decoding of both imported PNGs as well as read-only digest verification.

The focused native/source and stage checks passed 17/17 and Rust tree-sitter reported no errors in seventeen checked files. The 09:04 UTC browser source-link check visited 2,456 modules with zero unresolved imports. Managed native code and browser smoke tests are still pending.
